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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_5`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_0797209896bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l60: i64 = 0i64;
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
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = 1114723i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1114683i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1114726i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l7)?;
    ops::i32_store(vm, 0, l16, 20u32, l11)?;
    ops::i32_store(vm, 0, l16, 24u32, l15)?;
    l17 = l16;
    l18 = l17;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l22, host)?;
                l23 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l24 = l3;
                        l25 = 2i32;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                        l26 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l27 = s_i32_0;
                        ops::i32_store(vm, 0, l27, 0u32, l24)?;
                        ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                        ops::i32_store(vm, 0, l27, 8u32, l26)?;
                        l28 = l27;
                        return Ok(l28);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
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
                            s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l35 = l3;
                                    l36 = 2i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l35)?;
                                    ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l40, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l40, host)?;
                                            l41 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                            l3 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    l42 = l41;
                                                    return Ok(l42);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    'blk_13: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_7;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                                    l43 = l40;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                                                    l44 = s_i32_2;
                                                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                                                    ops::i32_store(vm, 0, l44, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l44, 16u32, l43)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l44, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l46 = l45;
                                                            return Ok(l46);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l47 = l3;
                                                            l48 = 1i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                                                            l49 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                            l50 = s_i32_0;
                                                            ops::i32_store(vm, 0, l50, 0u32, l47)?;
                                                            ops::i32_store8(vm, 0, l50, 4u32, l48)?;
                                                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                                                            l51 = l50;
                                                            return Ok(l51);
                                                        } else {
                                                        }
                                                    }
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
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l52, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l52, host)?;
            l53 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l54 = l53;
                    return Ok(l54);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    'blk_21: {
                        if l2 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l53, 8u32)?;
                            l55 = l52;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                            l56 = s_i32_2;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l56, 16u32, l55)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, s_i32_1, l56, host)?;
                            l57 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l58 = l57;
                                    return Ok(l58);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    l59 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                    'blk_25: {
                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            l60 = 1114112i64;
                                            l61 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l62 = s_i32_2;
                                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l59, 0i64, l62, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l63 = l3;
                                            l64 = 1i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                                            l65 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                            l66 = s_i32_0;
                                            ops::i32_store(vm, 0, l66, 0u32, l63)?;
                                            ops::i32_store8(vm, 0, l66, 4u32, l64)?;
                                            ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                            l67 = l66;
                                            return Ok(l67);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l68 = l3;
    l69 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    l71 = l70;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l72 = s_i32_0;
    ops::i32_store(vm, 0, l72, 0u32, l68)?;
    ops::i32_store8(vm, 0, l72, 4u32, l69)?;
    ops::i32_store(vm, 0, l72, 8u32, l71)?;
    vm.deduct_1(host)?;
    l73 = l72;
    return Ok(l73);
    }

    #[inline(never)]
    pub fn f_ed0cd21837b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_lt_u(l3, 2i64) != 0 {
            l4 = l0;
            return Ok(l4);
        } else {
        }
    }
    l5 = 1114112i64;
    l6 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_2;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l7, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l3, 1i64), l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l11 = l0;
            l12 = 1i64;
            l13 = ops::i64_sub(l3, 1i64);
            'blk_5: {
                if ops::i64_le_u(l12, l13) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l13, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l11, l12, l13, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    l17 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = l22;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_b91d5387f1ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    l6 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                break 'blk_1;
            }
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            l14 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l14, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l14, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l15 = ops::i64_add(l9, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l15, l8) != 0 {
                            l16 = 1114112i64;
                            l17 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_3;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l15, l18, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l15, 1i64);
                        } else {
                            l9 = l15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l14, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l14, 6i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l14, 203i32) != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_9;
                            }
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_2;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l22, host)?;
                            l23 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l23, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l23, host)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, l19) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l14, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_13;
                            }
                            l24 = 1114112i64;
                            l25 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l26 = s_i32_2;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l9, l26, host)?;
                            l27 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
                            l28 = s_i32_0;
                            'blk_15: {
                                if ops::i32_eq(l28, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l28, 2239i32);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                                    l29 = ops::i64_add(l9, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l29, l8) != 0 {
                                            l30 = 1114112i64;
                                            l31 = 0i64;
                                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l32 = s_i32_3;
                                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l29, l32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l29, 1i64);
                                        } else {
                                            l9 = l29;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l27, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l28, 271i32) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_19: {
                if ops::i32_ne(l14, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    l34 = l5;
                                    l35 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, l34)?;
                                    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                                    l38 = l37;
                                    return Ok(l38);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_23: {
                        if ops::i32_eq(l14, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l14, 260i32);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_25: {
                                if ops::i32_eq(l14, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l14, 261i32);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i64_gt_u(l6, 0i64);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l13, host)?;
            l39 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_28: {
                if ops::i32_ne(l39, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l39, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, s_i32_2, l6, l3, l4, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    l41 = l5;
                                    l42 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, l41)?;
                                    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                                    l45 = l44;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l40, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l46, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 14usize, l5, l13, l46, l6, l3, l4, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 4u32)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l48 = l47;
                            return Ok(l48);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l47, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l46, s_i32_1, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l46, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l5, l13, l46, l6, l3, l4, host)?;
                    l49 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            l50 = l5;
                            l51 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l53, 4u32, l51)?;
                            ops::i32_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            return Ok(l54);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l49, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l13, host)?;
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l55 = l5;
    l56 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    l57 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, l55)?;
    ops::i32_store8(vm, 0, l58, 4u32, l56)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_30ba28b0780c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                break 'blk_1;
            }
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l5, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_add(l2, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l8, l1) != 0 {
                            s_i64_0 = ops::i64_add(l8, 1i64);
                        } else {
                            s_i64_0 = l8;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l7, 203i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_7;
                            }
                            l9 = 1114112i64;
                            l10 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l11 = s_i32_2;
                            ops::i64_store(vm, 0, l11, 0u32, l9)?;
                            ops::i64_store(vm, 0, l11, 8u32, l10)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l11, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l12 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_9: {
                                if ops::i32_eq(l12, 204i32) != 0 {
                                    break 'blk_7;
                                } else {
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, 6i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_11;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l16, 7i32) != 0 {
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
                if ops::i32_eq(l7, 270i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_15;
                            }
                            l17 = 1114112i64;
                            l18 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_2;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l2, l19, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l20 = s_i32_0;
                            'blk_17: {
                                if ops::i32_eq(l20, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l20, 2239i32);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l21 = ops::i64_add(l2, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l21, l1) != 0 {
                                            s_i64_0 = ops::i64_add(l21, 1i64);
                                        } else {
                                            s_i64_0 = l21;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_20: {
                                if ops::i32_eq(l20, 271i32) != 0 {
                                    break 'blk_15;
                                } else {
                                }
                            }
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_21: {
                if ops::i32_ne(l7, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l7, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l22 = 1i32;
                            return Ok(l22);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
            l23 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_23: {
                if ops::i32_ne(l23, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l23, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l24 = 1i32;
                            return Ok(l24);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l6, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l26 = 1i32;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l25, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    return Ok(l27);
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = 0i32;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_08eeae167496_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_08eeae167496(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_08eeae167496_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ce275cd22a80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = 1114684i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l7;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l8)?;
            ops::i32_store8(vm, 0, l12, 4u32, l9)?;
            ops::i32_store8(vm, 0, l12, 5u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l19 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l19, host)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l7 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l21 = l7;
                                l22 = 0i32;
                                l23 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                l24 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l25 = s_i32_0;
                                ops::i32_store(vm, 0, l25, 0u32, l21)?;
                                ops::i32_store8(vm, 0, l25, 4u32, l22)?;
                                ops::i32_store8(vm, 0, l25, 5u32, l23)?;
                                ops::i32_store(vm, 0, l25, 8u32, l24)?;
                                l26 = l25;
                                return Ok(l26);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l27 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                        l28 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l2, host)?;
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                l29 = l7;
                                                l30 = 1i32;
                                                l31 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l32 = s_i32_0;
                                                ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                                ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                                l33 = l32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l34 = s_i32_0;
                                                ops::i32_store(vm, 0, l34, 0u32, l29)?;
                                                ops::i32_store8(vm, 0, l34, 4u32, l30)?;
                                                ops::i32_store8(vm, 0, l34, 5u32, l31)?;
                                                ops::i32_store(vm, 0, l34, 8u32, l33)?;
                                                l35 = l34;
                                                return Ok(l35);
                                            } else {
                                            }
                                        }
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
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l36 = l7;
    l37 = 1i32;
    l38 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, l36)?;
    ops::i32_store8(vm, 0, l41, 4u32, l37)?;
    ops::i32_store8(vm, 0, l41, 5u32, l38)?;
    ops::i32_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_a62a7501dc4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = 1114698i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = 1114112i64;
    l7 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_6;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l5, 1i32, l1, 0i32, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = l10;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store8(vm, 0, l15, 4u32, l12)?;
            ops::i32_store8(vm, 0, l15, 5u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                l22 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l22, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l10, l22, l2, host)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                        l10 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                        'blk_6: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l24 = l23;
                                return Ok(l24);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 5u32)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l25 = l10;
                                l26 = 1i32;
                                l27 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                l29 = l28;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                l30 = s_i32_0;
                                ops::i32_store(vm, 0, l30, 0u32, l25)?;
                                ops::i32_store8(vm, 0, l30, 4u32, l26)?;
                                ops::i32_store8(vm, 0, l30, 5u32, l27)?;
                                ops::i32_store(vm, 0, l30, 8u32, l29)?;
                                l31 = l30;
                                return Ok(l31);
                            } else {
                            }
                        }
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l32 = l10;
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
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_bff74eab5e9d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    l8 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l9)) != 0 {
                break 'blk_2;
            }
            l12 = 1114112i64;
            l13 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_2;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l11, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l15, host)?;
            l16 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l16, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l16, 2239i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
                    l17 = ops::i64_add(l11, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l17, l9) != 0 {
                            l18 = 1114112i64;
                            l19 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l20 = s_i32_3;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, l20, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                            l11 = ops::i64_add(l17, 1i64);
                        } else {
                            l11 = l17;
                        }
                    }
                    continue 'blk_3;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_7: {
                if ops::i32_eq(l16, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l21, host)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l22 = 1114372i64;
                            l23 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            l25 = l24;
                            l26 = l15;
                            l27 = 1114373i64;
                            l28 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_1;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            l30 = l29;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l31 = s_i32_1;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l31, 16u32, l25)?;
                            ops::i32_store(vm, 0, l31, 20u32, l26)?;
                            ops::i32_store(vm, 0, l31, 24u32, l30)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l8, l31, l2, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l33 = l32;
                                    return Ok(l33);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, s_i32_0, 0i64, host)?;
                                    l34 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                            l35 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                            l11 = ops::i64_add(l11, 1i64);
                                            continue 'blk_3;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                            l36 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l15, host)?;
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l37 = l8;
    l38 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l39 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, l37)?;
    ops::i32_store8(vm, 0, l40, 4u32, l38)?;
    ops::i32_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_99b30a2f8023(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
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
                if ops::i32_eq(l10, 2239i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l11 = ops::i64_add(l5, 1i64);
                    'blk_4: {
                        if ops::i64_lt_u(l11, l3) != 0 {
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l11, l14, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l5, 2i64), l3);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l16 = 1114367i64;
                                    l17 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l18 = s_i32_1;
                                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l18, host)?;
                                    l19 = 1114112i64;
                                    l20 = 0i64;
                                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l21 = s_i32_3;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l5, 2i64), l21, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                                    l5 = ops::i64_add(l5, 3i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, l1) != 0 {
                                    l22 = 1114367i64;
                                    l23 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l24 = s_i32_1;
                                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l24, host)?;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l15, host)?;
                            l5 = ops::i64_add(l11, 1i64);
                        } else {
                            l5 = l11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
                    l25 = ops::i64_add(l5, 1i64);
                    'blk_9: {
                        if ops::i64_lt_u(l25, l3) != 0 {
                            l26 = 1114112i64;
                            l27 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l28 = s_i32_3;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l28, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
                            l5 = ops::i64_add(l25, 1i64);
                        } else {
                            l5 = l25;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if l2 != 0 {
                            'blk_12: {
                                if ops::i64_eq(l5, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    'blk_13: {
                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l10, 262i32);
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
                }
            }
            l29 = s_i32_0;
            'blk_14: {
                if l29 != 0 {
                    l30 = 1114367i64;
                    l31 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_1;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l9, host)?;
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_91042a9fd245(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l5, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l16 = ops::i64_extend_i32_u(s_i32_0);
    l17 = 1114112i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l15, 0i64, l19, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l20 = s_i32_0;
    'blk_3: {
        if ops::i32_ge_u(l20, 584i32) != 0 {
            s_i32_0 = ops::i32_le_u(l20, 593i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_5: {
                if ops::i32_eq(l20, 610i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l20, 627i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l20, 638i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l20, 645i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l20, 646i32);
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
    l21 = s_i32_0;
    'blk_9: {
        if ops::i32_eq(l20, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l20, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l20, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l20, 2240i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_13: {
                                        if ops::i32_eq(l20, 2206i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_14: {
                                                if ops::i32_eq(l20, 2217i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_15: {
                                                        if ops::i32_eq(l20, 2223i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_16: {
                                                                if ops::i32_eq(l20, 2224i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_17: {
                                                                        if ops::i32_eq(l20, 2230i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_18: {
                                                                                if ops::i32_eq(l20, 2199i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_eq(l20, 2200i32);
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
    l22 = s_i32_0;
    'blk_19: {
        if ops::i64_gt_u(l16, 0i64) != 0 {
            'blk_20: {
                if ops::i32_eqz(l21) != 0 {
                    'blk_21: {
                        if ops::i32_eqz(l22) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
                                    'blk_23: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l15, host)?;
                                            'blk_24: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
    l23 = s_i32_0;
    'blk_25: {
        if ops::i32_eqz(l23) != 0 {
            l24 = l12;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l24)?;
            ops::i32_store8(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l5, host)?;
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l15, l30, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l3, l4, host)?;
    l33 = s_i32_0;
    l34 = l12;
    l35 = 1i32;
    l36 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l34)?;
    ops::i32_store8(vm, 0, l37, 4u32, l35)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_7bf55ae11c57(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    'blk_4: {
                        if ops::i32_eq(l8, l3) != 0 {
                            l9 = l4;
                            return Ok(l9);
                        } else {
                            l4 = ops::i64_add(l4, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l2;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_63d5328cb85d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = 1i64;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l5, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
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
            'blk_4: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    'blk_5: {
                        if ops::i32_eq(l9, 262i32) != 0 {
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l9, 263i32) != 0 {
                                    l4 = ops::i64_sub(l4, 1i64);
                                    'blk_7: {
                                        if ops::i64_eq(l4, 0i64) != 0 {
                                            l10 = l5;
                                            return Ok(l10);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    l5 = ops::i64_add(l5, 1i64);
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = l3;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e3c5746bce6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i64_i32_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, 271i32, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l3, l2) != 0 {
            l4 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 1i64), l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = ops::i64_lt_u(ops::i64_add(l1, 2i64), l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            l15 = ops::i64_add(l1, 2i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l12, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l18 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l19 = s_i32_0;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i64_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 2i64), l3, l2, host)?;
    l23 = s_i64_0;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_add(l23, 1i64), l3) != 0 {
            l24 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l25 = s_i32_0;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = 1i32;
    l30 = 263i32;
    l31 = ops::i64_add(l23, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i32_store(vm, 0, l32, 4u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_90e532a43c49_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8675375877181372739i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 2334956330750468464i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 4708267568373264999i64)?;
            ops::i32_store8(vm, 0, l8, 40u32, 83i32)?;
            ops::i32_store8(vm, 0, l8, 41u32, 77i32)?;
            ops::i32_store8(vm, 0, l8, 42u32, 32i32)?;
            ops::i32_store8(vm, 0, l8, 43u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 44u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 45u32, 100i32)?;
            ops::i32_store8(vm, 0, l8, 46u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l11));
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l2, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l12;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = l12;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 4708267568373264967i64)?;
            ops::i64_store(vm, 0, l21, 24u32, 2334382411613228371i64)?;
            ops::i64_store(vm, 0, l21, 32u32, 7598543892943762281i64)?;
            ops::i64_store(vm, 0, l21, 40u32, 7955925892589447022i64)?;
            ops::i32_store8(vm, 0, l21, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 49u32, 99i32)?;
            ops::i32_store8(vm, 0, l21, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l21, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l21, 52u32, 118i32)?;
            ops::i32_store8(vm, 0, l21, 53u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l19)?;
            ops::i32_store8(vm, 0, l23, 4u32, l20)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    'blk_4: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 0i64, l28, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 586i32) != 0 {
                    l29 = 1114112i64;
                    l30 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_2;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l25, 1i64, l31, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 615i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    l33 = l34;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, l2, host)?;
    l35 = s_i32_0;
    l36 = l5;
    'blk_6: {
        if l32 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l2, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l37 = l12;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 8675375877181372739i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 2334956330750468464i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 4708267568373264999i64)?;
                    ops::i32_store8(vm, 0, l39, 40u32, 83i32)?;
                    ops::i32_store8(vm, 0, l39, 41u32, 77i32)?;
                    ops::i32_store8(vm, 0, l39, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l39, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7526395108282430574i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l40, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l40, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l40, 27u32, 104i32)?;
                    ops::i32_store8(vm, 0, l40, 28u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l40, 30u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l39, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l37)?;
                    ops::i32_store8(vm, 0, l42, 4u32, l38)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, l2, host)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l45 = l12;
                    l46 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l45)?;
                    ops::i32_store8(vm, 0, l48, 4u32, l46)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l50 = l12;
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 7954799949753971271i64)?;
                    ops::i64_store(vm, 0, l52, 24u32, 8314040875788560756i64)?;
                    ops::i64_store(vm, 0, l52, 32u32, 7598807740088020512i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 2327608122520135030i64)?;
                    ops::i32_store8(vm, 0, l53, 24u32, 100i32)?;
                    ops::i32_store8(vm, 0, l53, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l53, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l53, 28u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l52, l53, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l54 = s_i32_1;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 8i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l54, 16u32, 7957695015293251440i64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l54, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    vm.deduct_1(host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l51)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l33 = s_i32_0;
        } else {
            l58 = l2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l59 = s_i32_2;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 16u32, l58)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l12, l25, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l61 = l12;
                    l62 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l62)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l65));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
            l33 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l33, l3, host)?;
    l66 = s_i32_0;
    let __t0 = l12;
    let __t1 = l66;
    let __t2 = l3;
    let __t3 = l35;
    let __t4 = l36;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_90e532a43c49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_90e532a43c49_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8deab181b043(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l14: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l6, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l6, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l6, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l6, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l6, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l6, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l6, 53u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l12, host)?;
    l13 = s_i32_0;
    l14 = 1116720i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l2, l13, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l2;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l18)?;
            ops::i32_store8(vm, 0, l21, 4u32, l19)?;
            ops::i32_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = l2;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 2338621054691339372i64)?;
            ops::i32_store8(vm, 0, l25, 48u32, 98i32)?;
            ops::i32_store8(vm, 0, l25, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l25, 50u32, 103i32)?;
            ops::i32_store8(vm, 0, l25, 51u32, 105i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 4909038443028750446i64)?;
            ops::i32_store8(vm, 0, l26, 24u32, 99i32)?;
            ops::i32_store8(vm, 0, l26, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l26, 26u32, 50i32)?;
            ops::i32_store8(vm, 0, l26, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l26, 28u32, 48i32)?;
            ops::i32_store8(vm, 0, l26, 29u32, 56i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l23)?;
            ops::i32_store8(vm, 0, l28, 4u32, l24)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.deduct_1(host)?;
            return Ok(l29);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l30 = l2;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l32, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l32, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l32, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l32, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l32, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l32, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l32, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l32, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l33, 16u32, 8241904378604054898i64)?;
            ops::i32_store8(vm, 0, l33, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l33, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l33, 26u32, 109i32)?;
            ops::i32_store8(vm, 0, l33, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l33, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l33, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l35 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l35, 0u32, l30)?;
            ops::i32_store8(vm, 0, l35, 4u32, l31)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    l37 = 0i32;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_2;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l40, host)?;
    l41 = 1114370i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l43, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    l44 = l1;
    l45 = l3;
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l48, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l49, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l49, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l51 = l2;
                    l52 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l54 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l54, 0u32, l51)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l44 = s_i32_0;
                    l45 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l44, l45, host)?;
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
            l58 = s_i32_0;
            'blk_11: {
                if ops::i64_ne(l45, 0i64) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l58, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
            l59 = s_i32_0;
            l60 = l2;
            l61 = 0i32;
            l62 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l60)?;
            ops::i32_store8(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        }
    }
    l56 = s_i32_0;
    'blk_12: {
        if l37 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l3, l67, host)?;
                    l68 = 1114371i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l70, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l71 = l2;
                    l72 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l73, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l73, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 7310579615589884272i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 99i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 47i32, host)?;
                    l75 = s_i32_1;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7575180353206837620i64)?;
                    ops::i64_store(vm, 0, l75, 24u32, 8243124909656711278i64)?;
                    ops::i64_store(vm, 0, l75, 32u32, 7956016060667479156i64)?;
                    ops::i32_store8(vm, 0, l75, 40u32, 103i32)?;
                    ops::i32_store8(vm, 0, l75, 41u32, 84i32)?;
                    ops::i32_store8(vm, 0, l75, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l75, 43u32, 87i32)?;
                    ops::i32_store8(vm, 0, l75, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l75, 45u32, 115i32)?;
                    ops::i32_store8(vm, 0, l75, 46u32, 109i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l75, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l76 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l77, 4u32, l72)?;
                    ops::i32_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    return Ok(l78);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
            l3 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_15: {
        if ops::i64_ne(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l79 = l2;
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l81, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l81, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l81, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l81, 40u32, 8243122676036563822i64)?;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l82 = s_i32_1;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 8390880615077987104i64)?;
            ops::i32_store8(vm, 0, l82, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l82, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l82, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l82, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l82, 28u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l81, l82, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 43i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 8314022522771697257i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 7956016061203816557i64)?;
            ops::i64_store(vm, 0, l83, 32u32, 7887324063362735463i64)?;
            ops::i32_store8(vm, 0, l83, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l83, 41u32, 110i32)?;
            ops::i32_store8(vm, 0, l83, 42u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            return Ok(l86);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l87 = 1114112i64;
            l88 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_2;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l89, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l90 = 1114112i64;
            l91 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l92 = s_i32_2;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l56, 0i64, l92, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l2, l93, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    l95 = l2;
                    l96 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l97 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l98, 4u32, l96)?;
                    ops::i32_store(vm, 0, l98, 8u32, l97)?;
                    l99 = l98;
                    return Ok(l99);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l100 = s_i32_0;
                    l101 = 1114112i64;
                    l102 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l103 = s_i32_2;
                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l100, 0i64, l103, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l104 = s_i32_0;
                    'blk_20: {
                        if ops::i32_ge_u(l104, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l104, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l104, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l104, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l104, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l104, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l104, 646i32);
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
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l105) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l100, host)?;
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
                            l56 = l100;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l56, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l2, l56, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l108 = l2;
                    l109 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    l110 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l111, 4u32, l109)?;
                    ops::i32_store(vm, 0, l111, 8u32, l110)?;
                    l112 = l111;
                    return Ok(l112);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
            l56 = s_i32_0;
        } else {
        }
    }
    l113 = l2;
    l114 = 1i32;
    vm.deduct_1(host)?;
    l115 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l116 = s_i32_0;
    ops::i32_store(vm, 0, l116, 0u32, l113)?;
    ops::i32_store8(vm, 0, l116, 4u32, l114)?;
    ops::i32_store(vm, 0, l116, 8u32, l115)?;
    l117 = l116;
    return Ok(l117);
    }

    #[inline(never)]
    pub fn f_b1fe8061a79c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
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
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 31i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = 127i64;
            l5 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_1;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 159i64;
                    l8 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_1;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            return Ok(l10);
        } else {
        }
    }
    l11 = 173i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l13, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1536i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l17, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l18 = 1541i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            return Ok(l21);
        } else {
        }
    }
    l22 = 1564i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l24, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l25 = 1757i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l27, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l28 = 1807i64;
                    l29 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_1;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l30, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l31 = 2192i64;
                            l32 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l33 = s_i32_1;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l33, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l34 = 2193i64;
                                    l35 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l36 = s_i32_1;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l36, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l37 = 2274i64;
                                    l38 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l39 = s_i32_1;
                                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l39, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l40 = 6158i64;
                                            l41 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l42 = s_i32_1;
                                            ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                            ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l42, host)?;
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
    'blk_13: {
        if s_i32_0 != 0 {
            l43 = 1i32;
            return Ok(l43);
        } else {
        }
    }
    l44 = 8203i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l46, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l47 = 8207i64;
            l48 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_1;
            ops::i64_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l49, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l50 = 8234i64;
            l51 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_1;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l52, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l53 = 8238i64;
                    l54 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_1;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l55, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l56 = 8288i64;
                    l57 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_1;
                    ops::i64_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l58, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l59 = 8303i64;
                            l60 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_1;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l61, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l62 = 1i32;
            return Ok(l62);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            return Ok(l63);
        } else {
        }
    }
    l64 = 57344i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l66, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l67 = 63743i64;
            l68 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l69 = s_i32_1;
            ops::i64_store(vm, 0, l69, 0u32, l67)?;
            ops::i64_store(vm, 0, l69, 8u32, l68)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l69, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l70 = 1i32;
            return Ok(l70);
        } else {
        }
    }
    l71 = 64976i64;
    l72 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l73, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l74 = 65007i64;
            l75 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_1;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l76, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l77 = 1i32;
            return Ok(l77);
        } else {
        }
    }
    l78 = 65279i64;
    l79 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_1;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l80, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l81 = 65529i64;
            l82 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_1;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l83, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    l84 = 65531i64;
                    l85 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_1;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l86, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l87 = 1i32;
            return Ok(l87);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l0, host)?;
    'blk_29: {
        if ops::i64_ge_u(ops::i64_and(s_i64_0, 65535i64), 65534i64) != 0 {
            l88 = 1i32;
            return Ok(l88);
        } else {
        }
    }
    l89 = 69821i64;
    l90 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l91 = s_i32_1;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l91, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l92 = 69837i64;
            l93 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l94 = s_i32_1;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l94, host)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l95 = 78896i64;
                    l96 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l97 = s_i32_1;
                    ops::i64_store(vm, 0, l97, 0u32, l95)?;
                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l97, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            l98 = 78911i64;
                            l99 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l100 = s_i32_1;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l100, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_33: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l101 = 113824i64;
                            l102 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l103 = s_i32_1;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l103, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l104 = 113827i64;
                                    l105 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l106 = s_i32_1;
                                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l106, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l107 = 119155i64;
                                    l108 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l109 = s_i32_1;
                                    ops::i64_store(vm, 0, l109, 0u32, l107)?;
                                    ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l109, host)?;
                                    'blk_36: {
                                        if s_i32_0 != 0 {
                                            l110 = 119162i64;
                                            l111 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l112 = s_i32_1;
                                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l112, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_37: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l113 = 917505i64;
                                            l114 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l115 = s_i32_1;
                                            ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                            ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, l115, host)?;
                                            'blk_38: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l116 = 917536i64;
                                                    l117 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l118 = s_i32_1;
                                                    ops::i64_store(vm, 0, l118, 0u32, l116)?;
                                                    ops::i64_store(vm, 0, l118, 8u32, l117)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l118, host)?;
                                                    'blk_39: {
                                                        if s_i32_0 != 0 {
                                                            l119 = 917631i64;
                                                            l120 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l121 = s_i32_1;
                                                            ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                                            ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l121, host)?;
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
    'blk_40: {
        if s_i32_0 != 0 {
            l122 = 1i32;
            return Ok(l122);
        } else {
        }
    }
    l123 = 983040i64;
    l124 = 0i64;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_1;
    ops::i64_store(vm, 0, l125, 0u32, l123)?;
    ops::i64_store(vm, 0, l125, 8u32, l124)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l125, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            l126 = 1048573i64;
            l127 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l128 = s_i32_1;
            ops::i64_store(vm, 0, l128, 0u32, l126)?;
            ops::i64_store(vm, 0, l128, 8u32, l127)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l128, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_42: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l129 = 1048576i64;
            l130 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l131 = s_i32_1;
            ops::i64_store(vm, 0, l131, 0u32, l129)?;
            ops::i64_store(vm, 0, l131, 8u32, l130)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l131, host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    l132 = 1114109i64;
                    l133 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l134 = s_i32_1;
                    ops::i64_store(vm, 0, l134, 0u32, l132)?;
                    ops::i64_store(vm, 0, l134, 8u32, l133)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l134, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l135 = s_i32_0;
    return Ok(l135);
    }

    #[inline(never)]
    pub fn f_a22b85ae0512(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, 0i32, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 67i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 33i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_4: {
                if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 1i64, 0i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 67i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_dfff0766e49b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = 1114686i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_1, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l7 = l6;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l7)?;
            ops::i32_store8(vm, 0, l11, 4u32, l8)?;
            ops::i32_store8(vm, 0, l11, 5u32, l9)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    l15 = s_i32_0;
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l16, l15) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l14, ops::i32_mul(l16, 4i32)), 0u32)?;
            l17 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l18 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l18, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l6, l18, host)?;
                        l19 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                        'blk_6: {
                            if s_i32_0 != 0 {
                                l20 = l6;
                                l21 = 0i32;
                                l22 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                                l23 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l24 = s_i32_0;
                                ops::i32_store(vm, 0, l24, 0u32, l20)?;
                                ops::i32_store8(vm, 0, l24, 4u32, l21)?;
                                ops::i32_store8(vm, 0, l24, 5u32, l22)?;
                                ops::i32_store(vm, 0, l24, 8u32, l23)?;
                                l25 = l24;
                                return Ok(l25);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                l26 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l26, host)?;
                                'blk_8: {
                                    if s_i32_0 != 0 {
                                        l27 = l6;
                                        l28 = 1i32;
                                        l29 = 1i32;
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
                                        return Ok(l33);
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
            l16 = ops::i32_add(l16, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l34 = l6;
    l35 = 1i32;
    l36 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, l34)?;
    ops::i32_store8(vm, 0, l39, 4u32, l35)?;
    ops::i32_store8(vm, 0, l39, 5u32, l36)?;
    ops::i32_store(vm, 0, l39, 8u32, l38)?;
    l40 = l39;
    return Ok(l40);
    }

    #[inline(never)]
    pub fn f_c6754b32feaf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store8(vm, 0, l8, 5u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1114698i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l15 = s_i32_6;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, l12, 1i32, l1, 0i32, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l17;
            l19 = 0i32;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l18)?;
            ops::i32_store8(vm, 0, l22, 4u32, l19)?;
            ops::i32_store8(vm, 0, l22, 5u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    l24 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
    l27 = s_i32_0;
    l28 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l28, l27) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
            l29 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l30 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l31 = 1114695i64;
                        l32 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l33 = s_i32_2;
                        ops::i64_store(vm, 0, l33, 0u32, l31)?;
                        ops::i64_store(vm, 0, l33, 8u32, l32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, l30, l33, 1i32, host)?;
                        l34 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                        'blk_7: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l35 = l34;
                                return Ok(l35);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
                        l36 = s_i32_0;
                        'blk_8: {
                            if ops::i32_eqz(l36) != 0 {
                                l37 = 1114720i64;
                                l38 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l39 = s_i32_2;
                                ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l17, l30, l39, 1i32, host)?;
                                l40 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
                                'blk_9: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l41 = l40;
                                        return Ok(l41);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l40, 5u32)?;
                                l36 = s_i32_0;
                            } else {
                            }
                        }
                        'blk_10: {
                            if l36 != 0 {
                                l24 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, l30, host)?;
                                l42 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l42, 4u32)?;
                                'blk_11: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l42, 5u32)?;
                                    }
                                }
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        l43 = l42;
                                        return Ok(l43);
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
            l28 = ops::i32_add(l28, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l44 = l17;
    l45 = 1i32;
    l46 = ops::i32_eqz(l24);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
    l48 = l47;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l44)?;
    ops::i32_store8(vm, 0, l49, 4u32, l45)?;
    ops::i32_store8(vm, 0, l49, 5u32, l46)?;
    ops::i32_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_023ccc3edf91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    l4 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l4, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_4: {
                if ops::i64_ge_u(l3, l2) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            l9 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l9, 2576i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eq(l9, 2577i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l9, 2674i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l9, 2675i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l9, 262i32) != 0 {
                    l10 = 1114374i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = 1114375i64;
                    l14 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_3;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l12, l15, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l9, 2672i32) != 0 {
                    l16 = 1114422i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114423i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_3;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l3, 1i64), l18, l21, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l9, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l9, 2679i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_13: {
                        if ops::i64_lt_u(l3, l2) != 0 {
                            l22 = 1114112i64;
                            l23 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l24 = s_i32_2;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l24, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_14: {
                                if ops::i32_eq(s_i32_0, 270i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                                    l25 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                                    l26 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                            l27 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l4 = ops::i64_sub(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = l3;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_7acd477f227e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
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
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            l9 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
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
                if ops::i32_eq(l9, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l9, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l9, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l9, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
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
                if ops::i32_eq(l9, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_11;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l13 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l13, 204i32) != 0 {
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
                if ops::i32_eq(l9, 270i32) != 0 {
                    l14 = 1114382i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114383i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l16, l19, host)?;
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
                if ops::i32_eq(l9, 260i32) != 0 {
                    l20 = 1114372i64;
                    l21 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_2;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = 1114373i64;
                    l24 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_3;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l22, l25, host)?;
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
                if ops::i32_eq(l9, 2211i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l26 = 1114112i64;
                            l27 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l28 = s_i32_2;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l28, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l29 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l29, 2240i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    'blk_21: {
                                        if ops::i32_ne(l29, 270i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                            l30 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                                                    l31 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                    l32 = 1116354i64;
                                                    l33 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l34 = s_i32_1;
                                                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l34, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                            l35 = 1114711i64;
                                                            l36 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l37 = s_i32_1;
                                                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l37, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                            vm.deduct_1(host)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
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
                    vm.deduct_1(host)?;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_25: {
                if ops::i32_eq(l9, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_26: {
                        if ops::i32_eq(l9, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l9, 2219i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_28: {
                                        if ops::i32_eq(l9, 2227i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_29: {
                                                if ops::i32_eq(l9, 2233i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l9, 2197i32);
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
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l38 = 1114112i64;
                            l39 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_2;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l40, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    l42 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l42, 8u32)?;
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
                if ops::i32_eq(l9, 2202i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            l43 = 1114112i64;
                            vm.deduct_1(host)?;
                            l44 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l45 = s_i32_2;
                            ops::i64_store(vm, 0, l45, 0u32, l43)?;
                            ops::i64_store(vm, 0, l45, 8u32, l44)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l45, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    l46 = l4;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l46, host)?;
                                    l47 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_7acd477f227e(vm, dispatch, g_map, c_map, l0, l46, l47, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l48 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, l48, host)?;
                                    l4 = l47;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l4, l2) != 0 {
                                    l49 = 1114112i64;
                                    l50 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l51 = s_i32_2;
                                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l51, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                                            l53 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l53, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l53, 8u32)?;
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
            vm.deduct_1(host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l54 = s_i32_0;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_a17657a17dd9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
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
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l3, l2) != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l7, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l7, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l7, 270i32) != 0 {
                    l8 = 1114382i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = 1114383i64;
                    l12 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l13 = s_i32_3;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l10, l13, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, 260i32) != 0 {
                    l14 = 1114372i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114373i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l16, l19, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l7, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_12;
                            }
                            l20 = 1114112i64;
                            l21 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l22 = s_i32_2;
                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l22, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l23 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_14: {
                                if ops::i32_eq(l23, 204i32) != 0 {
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
                if ops::i32_eq(l7, 2203i32) != 0 {
                    l24 = ops::i64_add(l3, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l24, host)?;
                    l25 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                            l26 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
                            l24 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l24, host)?;
                    l27 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l27, l2) != 0 {
                            s_i64_0 = l27;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l28 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l24, l28, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l29 = 1i32;
                            return Ok(l29);
                        } else {
                        }
                    }
                    l24 = l27;
                    'blk_19: {
                        if ops::i64_lt_u(l24, l2) != 0 {
                            l30 = 1114112i64;
                            l31 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l32 = s_i32_2;
                            ops::i64_store(vm, 0, l32, 0u32, l30)?;
                            ops::i64_store(vm, 0, l32, 8u32, l31)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l32, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l24, host)?;
                            l33 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
                            l24 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l24, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l24, host)?;
                            l24 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l24, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l34 = 1114112i64;
                                    l35 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l36 = s_i32_2;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l36, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 2205i32);
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l24 = ops::i64_add(l24, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l24, host)?;
                            l37 = s_i64_0;
                            'blk_25: {
                                if ops::i64_lt_u(l37, l2) != 0 {
                                    s_i64_0 = l37;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l38 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l24, l38, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l39 = 1i32;
                                    return Ok(l39);
                                } else {
                                }
                            }
                            l24 = l37;
                            'blk_27: {
                                if ops::i64_lt_u(l24, l2) != 0 {
                                    l40 = 1114112i64;
                                    l41 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l42 = s_i32_2;
                                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l24, l42, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l24, host)?;
                                    l43 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                    l24 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l44 = 1116315i64;
                    l45 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_2;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = 1116316i64;
                    l48 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_3;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l46, l49, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_29: {
                if ops::i32_eq(l7, 2240i32) != 0 {
                    vm.deduct_1(host)?;
                    l50 = 1116352i64;
                    l51 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_2;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = 1116353i64;
                    l54 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_3;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l52, l55, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_30: {
                if ops::i32_eq(l7, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2200i32);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    l56 = ops::i64_add(l3, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l56, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                            l58 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l58, 8u32)?;
                            l56 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l56, host)?;
                    l59 = s_i64_0;
                    'blk_33: {
                        if ops::i64_lt_u(l59, l2) != 0 {
                            s_i64_0 = l59;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l60 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l56, l60, host)?;
                    'blk_34: {
                        if s_i32_0 != 0 {
                            l61 = 1i32;
                            return Ok(l61);
                        } else {
                        }
                    }
                    l3 = l59;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_35: {
                if ops::i32_eq(l7, 2223i32) != 0 {
                    l62 = ops::i64_add(l3, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l62, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                            l64 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
                            l62 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l62, host)?;
                    l65 = s_i64_0;
                    'blk_37: {
                        if ops::i64_lt_u(l65, l2) != 0 {
                            s_i64_0 = l65;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l66 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l62, l66, host)?;
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l67 = 1i32;
                            return Ok(l67);
                        } else {
                        }
                    }
                    l3 = l65;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l7, 2217i32) != 0 {
                    l68 = 1116329i64;
                    l69 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_2;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = 1116330i64;
                    l72 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l73 = s_i32_3;
                    ops::i64_store(vm, 0, l73, 0u32, l71)?;
                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l70, l73, host)?;
                    l74 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_40: {
                        if ops::i64_lt_u(l74, l2) != 0 {
                            s_i64_2 = l74;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l75 = 1i32;
                            return Ok(l75);
                        } else {
                        }
                    }
                    l3 = l74;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_42: {
                if ops::i32_eq(l7, 2224i32) != 0 {
                    l76 = 1116336i64;
                    l77 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_2;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    l79 = 1116337i64;
                    l80 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_3;
                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l78, l81, host)?;
                    l82 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_43: {
                        if ops::i64_lt_u(l82, l2) != 0 {
                            s_i64_2 = l82;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l83 = 1i32;
                            return Ok(l83);
                        } else {
                        }
                    }
                    l3 = l82;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_45: {
                if ops::i32_eq(l7, 2230i32) != 0 {
                    l84 = 1116342i64;
                    l85 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_2;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = 1116343i64;
                    l88 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l89 = s_i32_3;
                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l86, l89, host)?;
                    l90 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_46: {
                        if ops::i64_lt_u(l90, l2) != 0 {
                            s_i64_2 = l90;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l91 = 1i32;
                            return Ok(l91);
                        } else {
                        }
                    }
                    l3 = l90;
                    continue 'blk_2;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l92 = 0i32;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_33b36f6d405b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l3 = s_i32_0;
    l4 = 0i32;
    l5 = 0i32;
    l6 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            l11 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l6, l2) != 0 {
                            l6 = l2;
                        } else {
                        }
                    }
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l11, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l11, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l11, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l11, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l6, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l11, 203i32) != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                break 'blk_10;
                            }
                            l12 = 1114112i64;
                            l13 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l14 = s_i32_2;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l14, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l15 = s_i32_0;
                            l6 = ops::i64_add(l6, 1i64);
                            'blk_12: {
                                if ops::i32_eq(l15, 204i32) != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l11, 270i32) != 0 {
                    l16 = 1114382i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114383i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_3;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l6, l18, l21, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l11, 260i32) != 0 {
                    l4 = 1i32;
                    l22 = 1114372i64;
                    l23 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_2;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = 1114373i64;
                    l26 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_3;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l6, l24, l27, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_15: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l4 = 1i32;
                        } else {
                        }
                    }
                    'blk_17: {
                        if ops::i32_eq(l11, 2199i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l11, 2200i32);
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l28 = ops::i64_add(l6, 1i64);
                            'blk_19: {
                                if ops::i64_lt_u(l28, l2) != 0 {
                                    l29 = 1114112i64;
                                    l30 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l31 = s_i32_2;
                                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l28, l31, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l28, host)?;
                                    l32 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                                            l33 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l33, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l11, 2203i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l11, 2217i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l11, 2224i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l11, 2230i32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l34 = ops::i64_add(l6, 2i64);
                                    'blk_26: {
                                        if ops::i64_lt_u(l34, l2) != 0 {
                                            l35 = 1114112i64;
                                            l36 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l37 = s_i32_2;
                                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l34, l37, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l34, host)?;
                                            l38 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                                                    l39 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l39, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    'blk_29: {
                                        if ops::i32_eq(l11, 2223i32) != 0 {
                                            l40 = ops::i64_add(l6, 3i64);
                                            'blk_30: {
                                                if ops::i64_lt_u(l40, l2) != 0 {
                                                    l41 = 1114112i64;
                                                    l42 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l43 = s_i32_2;
                                                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l40, l43, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l40, host)?;
                                                    l44 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                                            l45 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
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
                    l5 = ops::i32_eq(l11, 6i32);
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
            l46 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_33: {
                if ops::i32_ne(l46, s_i32_1) != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l46, l5, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            vm.deduct_1(host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    l4 = 1i32;
                } else {
                }
            }
            l5 = 0i32;
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l47 = s_i32_0;
    l48 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, l47)?;
    ops::i32_store8(vm, 0, l49, 4u32, l48)?;
    l50 = l49;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_45c6a999ec2c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i64 = 0i64;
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
    let mut l111: i32 = 0i32;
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
    let mut l137: i64 = 0i64;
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
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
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
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l3;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l6)?;
            ops::i32_store8(vm, 0, l11, 4u32, l7)?;
            ops::i32_store(vm, 0, l11, 8u32, l9)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l13 = l3;
            l14 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l13)?;
            ops::i32_store8(vm, 0, l19, 4u32, l14)?;
            ops::i32_store(vm, 0, l19, 8u32, l16)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l24, 64i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l26, 64i64, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_5: {
                l32 = 1114758i64;
                l33 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l34 = s_i32_2;
                ops::i64_store(vm, 0, l34, 0u32, l32)?;
                ops::i64_store(vm, 0, l34, 8u32, l33)?;
                l35 = 1114112i64;
                l36 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l37 = s_i32_4;
                ops::i64_store(vm, 0, l37, 0u32, l35)?;
                ops::i64_store(vm, 0, l37, 8u32, l36)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l31, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, 1i32, l34, 0i32, l37, 1i32, s_i32_6, host)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l39 = l3;
                        l40 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                        ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                        l42 = l41;
                        s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                        l43 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l44 = s_i32_0;
                        ops::i32_store(vm, 0, l44, 0u32, l39)?;
                        ops::i32_store8(vm, 0, l44, 4u32, l40)?;
                        ops::i32_store(vm, 0, l44, 8u32, l42)?;
                        ops::i32_store(vm, 0, l44, 12u32, l43)?;
                        l45 = l44;
                        return Ok(l45);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                l46 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                l47 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                l48 = s_i32_0;
                l49 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l49, l48) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                        l50 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l51, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l3, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l53 = l3;
                                    l54 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                    l57 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, l53)?;
                                    ops::i32_store8(vm, 0, l58, 4u32, l54)?;
                                    ops::i32_store(vm, 0, l58, 8u32, l56)?;
                                    ops::i32_store(vm, 0, l58, 12u32, l57)?;
                                    l59 = l58;
                                    return Ok(l59);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                            l60 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                            'blk_13: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l61 = 1114112i64;
                                    l62 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l63 = s_i32_2;
                                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l60, 0i64, l63, host)?;
                                    l64 = 1114696i64;
                                    l65 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l66 = s_i32_1;
                                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l66, host)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l67 = 1114112i64;
                                            l68 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l69 = s_i32_2;
                                            ops::i64_store(vm, 0, l69, 0u32, l67)?;
                                            ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l60, 2i64, l69, host)?;
                                            l70 = 1114686i64;
                                            l71 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l72 = s_i32_1;
                                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l72, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            l73 = 1114112i64;
                            l74 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l75 = s_i32_2;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l60, 1i64, l75, host)?;
                            l76 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l76, host)?;
                            l77 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, l76, l2, host)?;
                            l78 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l79 = l3;
                                    l80 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l81 = s_i32_0;
                                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                    l82 = l81;
                                    s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                                    l83 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, l79)?;
                                    ops::i32_store8(vm, 0, l84, 4u32, l80)?;
                                    ops::i32_store(vm, 0, l84, 8u32, l82)?;
                                    ops::i32_store(vm, 0, l84, 12u32, l83)?;
                                    l85 = l84;
                                    return Ok(l85);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l78, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l78, 8u32)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l86, host)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                            vm.deduct_1(host)?;
                            'blk_18: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l88 = 1114112i64;
                                    l89 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l90 = s_i32_2;
                                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l87, 0i64, l90, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l3, l51, host)?;
                                    l91 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                    l3 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l91, 4u32)?;
                                    'blk_20: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l92 = l3;
                                            l93 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l94 = s_i32_0;
                                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                                            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                                            l95 = l94;
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 12u32)?;
                                            l96 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l97 = s_i32_0;
                                            ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                            ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                            ops::i32_store(vm, 0, l97, 8u32, l95)?;
                                            ops::i32_store(vm, 0, l97, 12u32, l96)?;
                                            l98 = l97;
                                            return Ok(l98);
                                        } else {
                                        }
                                    }
                                    s_i32_2 = ops::i32_load(vm, 0, l91, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l76, 1i32, s_i32_2, l86, host)?;
                                    l86 = s_i32_0;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l76, l77, l86, 0i32, 1i32, host)?;
                            l99 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                    l102 = s_i32_0;
                                    l103 = 0i32;
                                    'blk_22: {
                                        'blk_23: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l103, l102) != 0 {
                                                break 'blk_22;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l101, ops::i32_mul(l103, 4i32)), 0u32)?;
                                            l104 = s_i32_0;
                                            'blk_24: {
                                                s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                                                l105 = s_i32_0;
                                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l105, host)?;
                                                l106 = s_i64_0;
                                                l107 = l106;
                                                s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                                'blk_25: {
                                                    if ops::i64_lt_u(l107, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l108 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l23, l107, host)?;
                                                        l109 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l110 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l110, 0u32, l108)?;
                                                        ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                                        s_i32_0 = l110;
                                                    } else {
                                                        l111 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l112 = s_i32_0;
                                                        ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                                        ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                                        l113 = l112;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                        l114 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l114, 0u32, l111)?;
                                                        ops::i32_store(vm, 0, l114, 4u32, l113)?;
                                                        s_i32_0 = l114;
                                                    }
                                                }
                                                l115 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
                                                'blk_26: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
                                                        l116 = s_i32_0;
                                                        s_i32_0 = l116;
                                                    } else {
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l117 = s_i32_0;
                                                        ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                                        ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                                        s_i32_0 = l117;
                                                    }
                                                }
                                                l118 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l118, l105, host)?;
                                                'blk_27: {
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l118, 4u32)?;
                                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                        l119 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l119, l118, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l119, l105, host)?;
                                                        l120 = l106;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l119, host)?;
                                                        l121 = s_i32_0;
                                                        s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                                                        'blk_28: {
                                                            if ops::i64_lt_u(l120, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l23, l120, l121, host)?;
                                                                l122 = 1i32;
                                                                l123 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l124 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l124, 0u32, l122)?;
                                                                ops::i32_store8(vm, 0, l124, 1u32, l123)?;
                                                                s_i32_0 = l124;
                                                            } else {
                                                                l125 = 0i32;
                                                                l126 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                l127 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l127, 0u32, l125)?;
                                                                ops::i32_store8(vm, 0, l127, 1u32, l126)?;
                                                                s_i32_0 = l127;
                                                            }
                                                        }
                                                        l128 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l128, 0u32)?;
                                                        'blk_29: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l128, 1u32)?;
                                                                l129 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l21, l104, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l103 = ops::i32_add(l103, 1i32);
                                            continue 'blk_23;
                                            break 'blk_23;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_30: {
                                if l2 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l76, l77, l86, 1i32, 1i32, host)?;
                                    l130 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
                                            l131 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
                                            l132 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l131, 4u32)?;
                                            l133 = s_i32_0;
                                            l134 = 0i32;
                                            'blk_32: {
                                                'blk_33: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l134, l133) != 0 {
                                                        break 'blk_32;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l132, ops::i32_mul(l134, 4i32)), 0u32)?;
                                                    l135 = s_i32_0;
                                                    'blk_34: {
                                                        s_i32_0 = ops::i32_load(vm, 0, l135, 4u32)?;
                                                        l136 = s_i32_0;
                                                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 21usize, l136, host)?;
                                                        l137 = s_i64_0;
                                                        l138 = l137;
                                                        s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                        'blk_35: {
                                                            if ops::i64_lt_u(l138, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l139 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l25, l138, host)?;
                                                                l140 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l141 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                                                                ops::i32_store(vm, 0, l141, 4u32, l140)?;
                                                                s_i32_0 = l141;
                                                            } else {
                                                                l142 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l143 = s_i32_0;
                                                                ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                                                                ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                                                                l144 = l143;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                l145 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l145, 0u32, l142)?;
                                                                ops::i32_store(vm, 0, l145, 4u32, l144)?;
                                                                s_i32_0 = l145;
                                                            }
                                                        }
                                                        l146 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                                                        'blk_36: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
                                                                l147 = s_i32_0;
                                                                s_i32_0 = l147;
                                                            } else {
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l148 = s_i32_0;
                                                                ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                                                                ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                                                                s_i32_0 = l148;
                                                            }
                                                        }
                                                        l149 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l149, l136, host)?;
                                                        'blk_37: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l149, 4u32)?;
                                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                                l150 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l150, l149, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l150, l136, host)?;
                                                                l151 = l137;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l150, host)?;
                                                                l152 = s_i32_0;
                                                                s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                                'blk_38: {
                                                                    if ops::i64_lt_u(l151, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 27usize, l25, l151, l152, host)?;
                                                                        l153 = 1i32;
                                                                        l154 = 0i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l155 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                        ops::i32_store8(vm, 0, l155, 1u32, l154)?;
                                                                        s_i32_0 = l155;
                                                                    } else {
                                                                        l156 = 0i32;
                                                                        l157 = 2i32;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                                        l158 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l158, 0u32, l156)?;
                                                                        ops::i32_store8(vm, 0, l158, 1u32, l157)?;
                                                                        s_i32_0 = l158;
                                                                    }
                                                                }
                                                                l159 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
                                                                'blk_39: {
                                                                    if s_i32_0 != 0 {
                                                                    } else {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l159, 1u32)?;
                                                                        l160 = s_i32_0;
                                                                    }
                                                                }
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l22, l135, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l134 = ops::i32_add(l134, 1i32);
                                                    continue 'blk_33;
                                                    break 'blk_33;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l49 = ops::i32_add(l49, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 2i64, host)?;
    l161 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l21, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l162 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
    'blk_40: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l164 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l165 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            l166 = l167;
            l168 = 0i32;
            l169 = l162;
            s_i32_0 = ops::i32_load(vm, 0, l169, 0u32)?;
            l170 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l169, 4u32)?;
            l171 = s_i32_0;
            l172 = 0i32;
            'blk_41: {
                'blk_42: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l172, l171) != 0 {
                        break 'blk_41;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l170, ops::i32_mul(l172, 4i32)), 0u32)?;
                    l173 = s_i32_0;
                    'blk_43: {
                        s_i32_0 = ops::i32_load(vm, 0, l173, 12u32)?;
                        l174 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
                        l175 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l174, 4u32)?;
                        l176 = s_i32_0;
                        l177 = 0i32;
                        'blk_44: {
                            'blk_45: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l177, l176) != 0 {
                                    break 'blk_44;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l175, ops::i32_mul(l177, 4i32)), 0u32)?;
                                l178 = s_i32_0;
                                'blk_46: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l166, l178, host)?;
                                    l166 = s_i32_0;
                                }
                                l177 = ops::i32_add(l177, 1i32);
                                continue 'blk_45;
                                break 'blk_45;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l173, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l163, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l173, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l164, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l173, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l165, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l173, 10u32)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                l168 = 1i32;
                            } else {
                            }
                        }
                    }
                    l172 = ops::i32_add(l172, 1i32);
                    continue 'blk_42;
                    break 'blk_42;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l163, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l4, host)?;
            l179 = s_i32_0;
            l180 = 0i32;
            l181 = 0i32;
            l182 = 1i32;
            vm.deduct_1(host)?;
            l183 = l168;
            l184 = 1i32;
            l185 = 1i32;
            l186 = 0i64;
            l187 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l188 = s_i32_1;
            ops::i64_store(vm, 0, l188, 0u32, l186)?;
            ops::i64_store(vm, 0, l188, 8u32, l187)?;
            l189 = l188;
            l190 = l4;
            l191 = l1;
            l192 = l166;
            l193 = l179;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l164, host)?;
            l194 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l165, host)?;
            l195 = s_i32_1;
            l196 = l162;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l197 = s_i32_1;
            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
            l198 = l197;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l199 = s_i32_1;
            ops::i32_store8(vm, 0, l199, 0u32, l180)?;
            ops::i32_store8(vm, 0, l199, 1u32, l181)?;
            ops::i32_store8(vm, 0, l199, 2u32, l182)?;
            ops::i32_store8(vm, 0, l199, 3u32, l183)?;
            ops::i32_store8(vm, 0, l199, 4u32, l184)?;
            ops::i32_store8(vm, 0, l199, 5u32, l185)?;
            ops::i32_store(vm, 0, l199, 8u32, l189)?;
            ops::i32_store(vm, 0, l199, 12u32, l190)?;
            ops::i32_store(vm, 0, l199, 16u32, l191)?;
            ops::i32_store(vm, 0, l199, 20u32, l192)?;
            ops::i32_store(vm, 0, l199, 24u32, l193)?;
            ops::i32_store(vm, 0, l199, 28u32, l194)?;
            ops::i32_store(vm, 0, l199, 32u32, l195)?;
            ops::i32_store(vm, 0, l199, 36u32, l196)?;
            ops::i32_store(vm, 0, l199, 40u32, l198)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l161, l199, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, s_i32_0, host)?;
    l200 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l200, 4u32)?;
    'blk_48: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l201 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
            l202 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 32i64, host)?;
            l203 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
            l204 = l205;
            l206 = 0i32;
            l207 = l200;
            s_i32_0 = ops::i32_load(vm, 0, l207, 0u32)?;
            l208 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l207, 4u32)?;
            l209 = s_i32_0;
            l210 = 0i32;
            'blk_49: {
                'blk_50: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l210, l209) != 0 {
                        break 'blk_49;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l208, ops::i32_mul(l210, 4i32)), 0u32)?;
                    l211 = s_i32_0;
                    'blk_51: {
                        s_i32_0 = ops::i32_load(vm, 0, l211, 12u32)?;
                        l212 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l212, 0u32)?;
                        l213 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l212, 4u32)?;
                        l214 = s_i32_0;
                        l215 = 0i32;
                        'blk_52: {
                            'blk_53: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l215, l214) != 0 {
                                    break 'blk_52;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l213, ops::i32_mul(l215, 4i32)), 0u32)?;
                                l216 = s_i32_0;
                                'blk_54: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l204, l216, host)?;
                                    l204 = s_i32_0;
                                }
                                l215 = ops::i32_add(l215, 1i32);
                                continue 'blk_53;
                                break 'blk_53;
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l211, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l201, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l211, 20u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l202, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l211, 24u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l203, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l211, 10u32)?;
                        'blk_55: {
                            if s_i32_0 != 0 {
                                l206 = 1i32;
                            } else {
                            }
                        }
                    }
                    l210 = ops::i32_add(l210, 1i32);
                    continue 'blk_50;
                    break 'blk_50;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l201, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, s_i32_0, l4, host)?;
            l217 = s_i32_0;
            l218 = 1i32;
            l219 = 0i32;
            l220 = 1i32;
            l221 = l206;
            l222 = 1i32;
            l223 = 1i32;
            l224 = 0i64;
            l225 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l226 = s_i32_1;
            ops::i64_store(vm, 0, l226, 0u32, l224)?;
            ops::i64_store(vm, 0, l226, 8u32, l225)?;
            l227 = l226;
            l228 = l4;
            l229 = l1;
            l230 = l204;
            l231 = l217;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l202, host)?;
            l232 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l203, host)?;
            l233 = s_i32_1;
            l234 = l200;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l235 = s_i32_1;
            ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
            ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
            l236 = l235;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
            l237 = s_i32_1;
            ops::i32_store8(vm, 0, l237, 0u32, l218)?;
            ops::i32_store8(vm, 0, l237, 1u32, l219)?;
            ops::i32_store8(vm, 0, l237, 2u32, l220)?;
            ops::i32_store8(vm, 0, l237, 3u32, l221)?;
            ops::i32_store8(vm, 0, l237, 4u32, l222)?;
            ops::i32_store8(vm, 0, l237, 5u32, l223)?;
            ops::i32_store(vm, 0, l237, 8u32, l227)?;
            ops::i32_store(vm, 0, l237, 12u32, l228)?;
            ops::i32_store(vm, 0, l237, 16u32, l229)?;
            ops::i32_store(vm, 0, l237, 20u32, l230)?;
            ops::i32_store(vm, 0, l237, 24u32, l231)?;
            ops::i32_store(vm, 0, l237, 28u32, l232)?;
            ops::i32_store(vm, 0, l237, 32u32, l233)?;
            ops::i32_store(vm, 0, l237, 36u32, l234)?;
            ops::i32_store(vm, 0, l237, 40u32, l236)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l161, l237, host)?;
        } else {
        }
    }
    l238 = l3;
    l239 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l161, host)?;
    l240 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l241 = s_i32_0;
    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
    l242 = l241;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l243 = s_i32_0;
    ops::i32_store(vm, 0, l243, 0u32, l238)?;
    ops::i32_store8(vm, 0, l243, 4u32, l239)?;
    ops::i32_store(vm, 0, l243, 8u32, l240)?;
    ops::i32_store(vm, 0, l243, 12u32, l242)?;
    l244 = l243;
    vm.deduct_1(host)?;
    return Ok(l244);
    }

    #[inline(never)]
    pub fn f_e011f15ff5cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l3, l2) != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l7, 2577i32) != 0 {
                    l8 = 1i32;
                    return Ok(l8);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l7, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 247i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_8: {
                        if ops::i32_eq(l7, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 250i32);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l7, 270i32) != 0 {
                    l9 = 1114382i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    l12 = 1114383i64;
                    l13 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_3;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l11, l14, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l7, 260i32) != 0 {
                    l15 = 1114372i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114373i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l17, l20, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l7, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_13;
                            }
                            l21 = 1114112i64;
                            l22 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l23 = s_i32_2;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l24 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l24, 204i32) != 0 {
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
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l25 = 0i32;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_79b6e8c45e4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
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
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l4, 0i64, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 2240i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l3;
            return Ok(l9);
        } else {
        }
    }
    l10 = 1114112i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l4, ops::i64_sub(l5, 1i64), l12, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 2241i32) != 0 {
            l13 = l3;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
    l14 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l4, l14, host)?;
    l15 = s_i64_0;
    l16 = ops::i64_sub(l5, 1i64);
    'blk_4: {
        if ops::i64_gt_u(l15, l16) != 0 {
            l17 = l3;
            return Ok(l17);
        } else {
        }
    }
    l18 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, 24i64, host)?;
            l19 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l20, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l20, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l20, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l20, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l20, 20u32, 95i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l19, l20, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l0, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l19, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l19, host)?;
            l18 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, ops::i64_add(l5, 16i64), host)?;
    l21 = s_i32_0;
    l22 = 1116315i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l21, l24, host)?;
    s_i32_0 = l21;
    'blk_6: {
        if l1 != 0 {
            l25 = 1114629i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_1 = l27;
        } else {
            l28 = 1114630i64;
            l29 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            s_i32_1 = l30;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l21, s_i32_1, host)?;
    l31 = l4;
    l32 = l14;
    l33 = l15;
    'blk_7: {
        if ops::i64_le_u(l32, l33) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
            s_i32_0 = ops::i64_le_u(l33, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l34 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l31, l32, l33, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l34)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            s_i32_0 = l36;
        } else {
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            s_i32_0 = l40;
        }
    }
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
            l42 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l21, l42, host)?;
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l21, s_i32_1, host)?;
    l43 = l4;
    l44 = l15;
    l45 = l16;
    'blk_10: {
        if ops::i64_le_u(l44, l45) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
            s_i32_0 = ops::i64_le_u(l45, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l46 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l43, l44, l45, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l46)?;
            ops::i32_store(vm, 0, l48, 4u32, l47)?;
            s_i32_0 = l48;
        } else {
            vm.deduct_1(host)?;
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l49)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            s_i32_0 = l52;
        }
    }
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
            l54 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l21, l54, host)?;
        } else {
        }
    }
    l55 = 1116316i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l21, l57, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l21, host)?;
    l58 = s_i32_0;
    return Ok(l58);
    }

    #[inline(never)]
    pub fn f_4ea2abab7884(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l80: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l5)?;
            ops::i32_store8(vm, 0, l14, 4u32, l6)?;
            ops::i32_store(vm, 0, l14, 8u32, l8)?;
            ops::i32_store8(vm, 0, l14, 12u32, l9)?;
            ops::i32_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l4;
            l19 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l20 = s_i32_0;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l18)?;
            ops::i32_store8(vm, 0, l26, 4u32, l19)?;
            ops::i32_store(vm, 0, l26, 8u32, l20)?;
            ops::i32_store8(vm, 0, l26, 12u32, l21)?;
            ops::i32_store(vm, 0, l26, 16u32, l23)?;
            ops::i32_store(vm, 0, l26, 20u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 5u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l28 = l4;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l28)?;
            ops::i32_store8(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store8(vm, 0, l36, 12u32, l32)?;
            ops::i32_store(vm, 0, l36, 16u32, l33)?;
            ops::i32_store(vm, 0, l36, 20u32, l35)?;
            l37 = l36;
            vm.deduct_1(host)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l4, l16, l2, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l39 = l4;
            l40 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l39)?;
            ops::i32_store8(vm, 0, l47, 4u32, l40)?;
            ops::i32_store(vm, 0, l47, 8u32, l41)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l47, 12u32, l42)?;
            ops::i32_store(vm, 0, l47, 16u32, l44)?;
            ops::i32_store(vm, 0, l47, 20u32, l46)?;
            l48 = l47;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l49 = l4;
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            l53 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l49)?;
            ops::i32_store8(vm, 0, l58, 4u32, l50)?;
            ops::i32_store(vm, 0, l58, 8u32, l52)?;
            ops::i32_store8(vm, 0, l58, 12u32, l53)?;
            ops::i32_store(vm, 0, l58, 16u32, l55)?;
            ops::i32_store(vm, 0, l58, 20u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l60, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_2;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l61, 0i64, l64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            l65 = ops::i32_eqz(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l66 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l1, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l1, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 2i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l69 = l4;
                            l70 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                            l71 = s_i32_0;
                            l72 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, l69)?;
                            ops::i32_store8(vm, 0, l77, 4u32, l70)?;
                            ops::i32_store(vm, 0, l77, 8u32, l71)?;
                            ops::i32_store8(vm, 0, l77, 12u32, l72)?;
                            ops::i32_store(vm, 0, l77, 16u32, l74)?;
                            ops::i32_store(vm, 0, l77, 20u32, l76)?;
                            l78 = l77;
                            return Ok(l78);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 1i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                            'blk_11: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    l80 = 1114112i64;
                                    l81 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l82 = s_i32_2;
                                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l79, 0i64, l82, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l65 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_13: {
                        if ops::i32_eqz(l65) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l4, l16, host)?;
                            l83 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                            'blk_14: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l84 = l4;
                                    l85 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                                    l86 = s_i32_0;
                                    l87 = 0i32;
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
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, l84)?;
                                    ops::i32_store8(vm, 0, l92, 4u32, l85)?;
                                    ops::i32_store(vm, 0, l92, 8u32, l86)?;
                                    ops::i32_store8(vm, 0, l92, 12u32, l87)?;
                                    ops::i32_store(vm, 0, l92, 16u32, l89)?;
                                    ops::i32_store(vm, 0, l92, 20u32, l91)?;
                                    l93 = l92;
                                    return Ok(l93);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                            l66 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l16, l65, l66, l60, host)?;
            l60 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 16usize, l16, l1, l60, l2, 0i32, host)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l95 = l4;
            l96 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l97 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            l98 = l97;
            l99 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, l95)?;
            ops::i32_store8(vm, 0, l104, 4u32, l96)?;
            ops::i32_store(vm, 0, l104, 8u32, l98)?;
            ops::i32_store8(vm, 0, l104, 12u32, l99)?;
            ops::i32_store(vm, 0, l104, 16u32, l101)?;
            ops::i32_store(vm, 0, l104, 20u32, l103)?;
            l105 = l104;
            return Ok(l105);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l106 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    l107 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
    l109 = s_i32_0;
    l110 = 0i32;
    'blk_16: {
        'blk_17: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l110, l109) != 0 {
                break 'blk_16;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l108, ops::i32_mul(l110, 4i32)), 0u32)?;
            l111 = s_i32_0;
            'blk_18: {
                'blk_19: {
                    if ops::i32_eqz(l2) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l111, 8u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_20: {
                    if s_i32_0 != 0 {
                        break 'blk_18;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 18usize, 24i64, host)?;
                l112 = s_i32_0;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                l113 = s_i32_1;
                ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                ops::i32_store(vm, 0, l113, 4u32, 10i32)?;
                ops::i32_store(vm, 0, l113, 8u32, 10i32)?;
                ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                ops::i64_store(vm, 0, l113, 16u32, 7232614358460819236i64)?;
                ops::i32_store8(vm, 0, l113, 24u32, 99i32)?;
                ops::i32_store8(vm, 0, l113, 25u32, 95i32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l112, l113, host)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l16, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l112, s_i32_1, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l112, host)?;
                l114 = s_i32_0;
                s_i32_1 = ops::i32_load8_u(vm, 0, l111, 8u32)?;
                l115 = s_i32_1;
                l116 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l111, 9u32)?;
                l117 = s_i32_1;
                s_i32_1 = ops::i32_load8_u(vm, 0, l111, 10u32)?;
                l118 = s_i32_1;
                l119 = 0i32;
                s_i32_1 = ops::i32_load8_u(vm, 0, l111, 9u32)?;
                l120 = s_i32_1;
                l121 = l1;
                l122 = l114;
                l123 = l114;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l124 = s_i32_1;
                ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                ops::i32_store(vm, 0, l124, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l124, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l124, 16u32, l123)?;
                l125 = l124;
                s_i32_1 = ops::i32_load(vm, 0, l111, 12u32)?;
                l126 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l111, 16u32)?;
                l127 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l111, 20u32)?;
                l128 = s_i32_1;
                s_i32_1 = ops::i32_load(vm, 0, l111, 24u32)?;
                l129 = s_i32_1;
                l130 = l111;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                l131 = s_i32_1;
                ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                ops::i32_store(vm, 0, l131, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l131, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l131, 16u32, l130)?;
                l132 = l131;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l133 = s_i32_1;
                ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                l134 = l133;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l135 = s_i32_1;
                ops::i32_store8(vm, 0, l135, 0u32, l115)?;
                ops::i32_store8(vm, 0, l135, 1u32, l116)?;
                ops::i32_store8(vm, 0, l135, 2u32, l117)?;
                ops::i32_store8(vm, 0, l135, 3u32, l118)?;
                ops::i32_store8(vm, 0, l135, 4u32, l119)?;
                ops::i32_store8(vm, 0, l135, 5u32, l120)?;
                ops::i32_store(vm, 0, l135, 8u32, l121)?;
                ops::i32_store(vm, 0, l135, 12u32, l122)?;
                ops::i32_store(vm, 0, l135, 16u32, l125)?;
                ops::i32_store(vm, 0, l135, 20u32, l126)?;
                ops::i32_store(vm, 0, l135, 24u32, l127)?;
                ops::i32_store(vm, 0, l135, 28u32, l128)?;
                ops::i32_store(vm, 0, l135, 32u32, l129)?;
                ops::i32_store(vm, 0, l135, 36u32, l132)?;
                ops::i32_store(vm, 0, l135, 40u32, l134)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l106, l135, host)?;
            }
            l110 = ops::i32_add(l110, 1i32);
            continue 'blk_17;
            break 'blk_17;
        }
    }
    l136 = l4;
    l137 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    l139 = l138;
    l140 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    l142 = l141;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l106, host)?;
    l143 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l144 = s_i32_0;
    ops::i32_store(vm, 0, l144, 0u32, l136)?;
    ops::i32_store8(vm, 0, l144, 4u32, l137)?;
    ops::i32_store(vm, 0, l144, 8u32, l139)?;
    ops::i32_store8(vm, 0, l144, 12u32, l140)?;
    ops::i32_store(vm, 0, l144, 16u32, l142)?;
    ops::i32_store(vm, 0, l144, 20u32, l143)?;
    l145 = l144;
    return Ok(l145);
    }

    #[inline(never)]
    pub fn f_2503bf939ca9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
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
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 4i64, host)?;
    l14 = s_i32_0;
    l15 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                l23 = s_i32_0;
                l24 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l24, l23) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
                        l25 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
                            l26 = s_i32_0;
                            l27 = 1114414i64;
                            l28 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_1;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            l30 = l29;
                            l31 = l20;
                            l32 = l26;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l33 = s_i32_1;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l33, 16u32, l30)?;
                            ops::i32_store(vm, 0, l33, 20u32, l31)?;
                            ops::i32_store(vm, 0, l33, 24u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l33, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l35 = l3;
                                    l36 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                                    l38 = l37;
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                                    l39 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, l35)?;
                                    ops::i32_store8(vm, 0, l40, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l40, 8u32, l38)?;
                                    ops::i32_store(vm, 0, l40, 12u32, l39)?;
                                    l41 = l40;
                                    return Ok(l41);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                            l44 = s_i32_0;
                            l45 = 0i32;
                            'blk_9: {
                                'blk_10: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l45, l44) != 0 {
                                        break 'blk_9;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l43, ops::i32_mul(l45, 4i32)), 0u32)?;
                                    l46 = s_i32_0;
                                    'blk_11: {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l46, host)?;
                                        'blk_12: {
                                            if s_i32_0 != 0 {
                                                break 'blk_11;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l46, host)?;
                                        l12 = s_i32_0;
                                        l47 = 1114722i64;
                                        l48 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l49 = s_i32_2;
                                        ops::i64_store(vm, 0, l49, 0u32, l47)?;
                                        ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                        l50 = 1114112i64;
                                        l51 = 0i64;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l52 = s_i32_4;
                                        ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                        ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l46, host)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, 1i32, l49, 0i32, l52, 1i32, s_i32_6, host)?;
                                        l53 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                                        l3 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                                        'blk_13: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l54 = l3;
                                                l55 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l56 = s_i32_0;
                                                ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                                ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                                l57 = l56;
                                                s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                                                l58 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l59 = s_i32_0;
                                                ops::i32_store(vm, 0, l59, 0u32, l54)?;
                                                ops::i32_store8(vm, 0, l59, 4u32, l55)?;
                                                ops::i32_store(vm, 0, l59, 8u32, l57)?;
                                                ops::i32_store(vm, 0, l59, 12u32, l58)?;
                                                l60 = l59;
                                                return Ok(l60);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                                        l61 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                                        l62 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                        l63 = s_i32_0;
                                        l64 = 0i32;
                                        'blk_14: {
                                            'blk_15: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l64, l63) != 0 {
                                                    break 'blk_14;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                                                l65 = s_i32_0;
                                                'blk_16: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                                                    l66 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l66, host)?;
                                                    'blk_17: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l3, l66, host)?;
                                                    l67 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            l68 = l3;
                                                            l69 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l70 = s_i32_0;
                                                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                                            l71 = l70;
                                                            s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                            l72 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l73 = s_i32_0;
                                                            ops::i32_store(vm, 0, l73, 0u32, l68)?;
                                                            ops::i32_store8(vm, 0, l73, 4u32, l69)?;
                                                            ops::i32_store(vm, 0, l73, 8u32, l71)?;
                                                            ops::i32_store(vm, 0, l73, 12u32, l72)?;
                                                            l74 = l73;
                                                            return Ok(l74);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
                                                    l75 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                                                    'blk_20: {
                                                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l76 = 1114112i64;
                                                    l77 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l78 = s_i32_2;
                                                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                                                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l75, 0i64, l78, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                    'blk_21: {
                                                        if ops::i32_ne(s_i32_0, 584i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l79 = 1114112i64;
                                                            l80 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l81 = s_i32_2;
                                                            ops::i64_store(vm, 0, l81, 0u32, l79)?;
                                                            ops::i64_store(vm, 0, l81, 8u32, l80)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l75, 2i64, l81, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_ne(s_i32_0, 595i32);
                                                        }
                                                    }
                                                    'blk_22: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    l82 = 1114112i64;
                                                    l83 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l84 = s_i32_2;
                                                    ops::i64_store(vm, 0, l84, 0u32, l82)?;
                                                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, l75, 1i64, l84, host)?;
                                                    l85 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l85, host)?;
                                                    l86 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l86, host)?;
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            break 'blk_16;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l13, l86, host)?;
                                                    l13 = s_i32_0;
                                                    l87 = 1114392i64;
                                                    l88 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l89 = s_i32_2;
                                                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                                                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l3, l86, l89, 1i32, host)?;
                                                    l90 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                                                    l3 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                                                    'blk_24: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l91 = l3;
                                                            l92 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l93 = s_i32_0;
                                                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                                            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                                            l94 = l93;
                                                            s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                                                            l95 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l96 = s_i32_0;
                                                            ops::i32_store(vm, 0, l96, 0u32, l91)?;
                                                            ops::i32_store8(vm, 0, l96, 4u32, l92)?;
                                                            ops::i32_store(vm, 0, l96, 8u32, l94)?;
                                                            ops::i32_store(vm, 0, l96, 12u32, l95)?;
                                                            l97 = l96;
                                                            return Ok(l97);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 5u32)?;
                                                    l98 = s_i32_0;
                                                    'blk_25: {
                                                        if ops::i32_eqz(l98) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l3, l85, host)?;
                                                            l99 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                                                            l3 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
                                                            'blk_26: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    vm.deduct_1(host)?;
                                                                    l100 = l3;
                                                                    l101 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l102 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                                                    l103 = l102;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l99, 8u32)?;
                                                                    l104 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l105 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l105, 0u32, l100)?;
                                                                    ops::i32_store8(vm, 0, l105, 4u32, l101)?;
                                                                    ops::i32_store(vm, 0, l105, 8u32, l103)?;
                                                                    ops::i32_store(vm, 0, l105, 12u32, l104)?;
                                                                    l106 = l105;
                                                                    return Ok(l106);
                                                                } else {
                                                                }
                                                            }
                                                            vm.deduct_1(host)?;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 5u32)?;
                                                            l98 = s_i32_0;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_27: {
                                                        if l98 != 0 {
                                                            l107 = l85;
                                                            l108 = l86;
                                                            l109 = l20;
                                                            l110 = l26;
                                                            vm.deduct_1(host)?;
                                                            l111 = 0i32;
                                                            l112 = 0i32;
                                                            l113 = 0i32;
                                                            l114 = 0i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l115 = s_i32_1;
                                                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                                            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                                            l116 = l115;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l117 = s_i32_1;
                                                            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                                            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                                            l118 = l117;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                                            l119 = s_i32_1;
                                                            ops::i32_store(vm, 0, l119, 0u32, l107)?;
                                                            ops::i32_store(vm, 0, l119, 4u32, l108)?;
                                                            ops::i32_store(vm, 0, l119, 8u32, l109)?;
                                                            ops::i32_store(vm, 0, l119, 12u32, l110)?;
                                                            ops::i32_store8(vm, 0, l119, 16u32, l111)?;
                                                            ops::i32_store8(vm, 0, l119, 17u32, l112)?;
                                                            ops::i32_store8(vm, 0, l119, 18u32, l113)?;
                                                            ops::i32_store8(vm, 0, l119, 19u32, l114)?;
                                                            ops::i32_store(vm, 0, l119, 20u32, l116)?;
                                                            ops::i32_store(vm, 0, l119, 24u32, l118)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l14, l119, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l64 = ops::i32_add(l64, 1i32);
                                                continue 'blk_15;
                                                break 'blk_15;
                                            }
                                        }
                                    }
                                    l45 = ops::i32_add(l45, 1i32);
                                    continue 'blk_10;
                                    break 'blk_10;
                                }
                            }
                        }
                        l24 = ops::i32_add(l24, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l14, host)?;
    l120 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
    'blk_28: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l121 = l3;
            l122 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_0;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            l124 = l123;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            l126 = l125;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, l121)?;
            ops::i32_store8(vm, 0, l127, 4u32, l122)?;
            ops::i32_store(vm, 0, l127, 8u32, l124)?;
            ops::i32_store(vm, 0, l127, 12u32, l126)?;
            l128 = l127;
            return Ok(l128);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
    'blk_29: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l129 = s_i32_0;
            l130 = l120;
            s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
            l131 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
            l132 = s_i32_0;
            l133 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l133, l132) != 0 {
                        break 'blk_30;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l131, ops::i32_mul(l133, 4i32)), 0u32)?;
                    l134 = s_i32_0;
                    'blk_32: {
                        s_i32_1 = ops::i32_load(vm, 0, l134, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l3, s_i32_1, host)?;
                        l135 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
                        l3 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l135, 4u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l136 = l3;
                                l137 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l138 = s_i32_0;
                                ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                                ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                                l139 = l138;
                                s_i32_0 = ops::i32_load(vm, 0, l135, 8u32)?;
                                l140 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l141 = s_i32_0;
                                ops::i32_store(vm, 0, l141, 0u32, l136)?;
                                ops::i32_store8(vm, 0, l141, 4u32, l137)?;
                                ops::i32_store(vm, 0, l141, 8u32, l139)?;
                                ops::i32_store(vm, 0, l141, 12u32, l140)?;
                                l142 = l141;
                                return Ok(l142);
                            } else {
                            }
                        }
                        l143 = l134;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l135, 5u32)?;
                        l144 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                        l145 = s_i32_1;
                        vm.memory_copy(0, 0, l145, l143, 28i32, host)?;
                        ops::i32_store8(vm, 0, l145, 16u32, l144)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l129, l145, host)?;
                    }
                    l133 = ops::i32_add(l133, 1i32);
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l129, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
            l120 = s_i32_0;
        } else {
        }
    }
    l146 = l120;
    s_i32_0 = ops::i32_load(vm, 0, l146, 0u32)?;
    l147 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
    l148 = s_i32_0;
    l149 = 0i32;
    'blk_34: {
        'blk_35: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l149, l148) != 0 {
                break 'blk_34;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l147, ops::i32_mul(l149, 4i32)), 0u32)?;
            l150 = s_i32_0;
            'blk_36: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l3, l150, host)?;
                l151 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l151, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                'blk_37: {
                    if s_i32_0 != 0 {
                        l152 = l3;
                        l153 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l154 = s_i32_0;
                        ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                        ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                        l155 = l154;
                        s_i32_0 = ops::i32_load(vm, 0, l151, 12u32)?;
                        l156 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l157 = s_i32_0;
                        ops::i32_store(vm, 0, l157, 0u32, l152)?;
                        ops::i32_store8(vm, 0, l157, 4u32, l153)?;
                        ops::i32_store(vm, 0, l157, 8u32, l155)?;
                        ops::i32_store(vm, 0, l157, 12u32, l156)?;
                        l158 = l157;
                        return Ok(l158);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_38: {
                    if s_i32_0 != 0 {
                        l159 = l3;
                        l160 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                        l161 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                        l162 = s_i32_0;
                        ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                        ops::i32_store(vm, 0, l162, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l162, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l162, 16u32, l161)?;
                        l163 = l162;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l164 = s_i32_0;
                        ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                        ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                        l165 = l164;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l166 = s_i32_0;
                        ops::i32_store(vm, 0, l166, 0u32, l159)?;
                        ops::i32_store8(vm, 0, l166, 4u32, l160)?;
                        ops::i32_store(vm, 0, l166, 8u32, l163)?;
                        ops::i32_store(vm, 0, l166, 12u32, l165)?;
                        l167 = l166;
                        return Ok(l167);
                    } else {
                    }
                }
            }
            l149 = ops::i32_add(l149, 1i32);
            continue 'blk_35;
            break 'blk_35;
        }
    }
    l168 = l3;
    l169 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
    l171 = l170;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l172 = s_i32_0;
    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
    l173 = l172;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l174 = s_i32_0;
    ops::i32_store(vm, 0, l174, 0u32, l168)?;
    ops::i32_store8(vm, 0, l174, 4u32, l169)?;
    ops::i32_store(vm, 0, l174, 8u32, l171)?;
    ops::i32_store(vm, 0, l174, 12u32, l173)?;
    l175 = l174;
    return Ok(l175);
    }

    #[inline(never)]
    pub fn f_4f8d85c16174(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = l3;
    l6 = l1;
    l7 = l2;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l12 = s_i32_0;
                l13 = 1114112i64;
                l14 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                l15 = s_i32_2;
                ops::i64_store(vm, 0, l15, 0u32, l13)?;
                ops::i64_store(vm, 0, l15, 8u32, l14)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l12, 0i64, l15, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l17 = ops::i32_eq(s_i32_0, 1927i32);
                l18 = ops::i32_eq(l16, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l19 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_4: {
                    if ops::i32_eq(l16, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l16, 2192i32);
                    }
                }
                l20 = s_i32_0;
                l21 = l6;
                'blk_5: {
                    if l17 != 0 {
                        s_i32_0 = l18;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l6, 0i32, host)?;
                        l22 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                        'blk_7: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l23 = l22;
                                return Ok(l23);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                        l24 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l25 = l24;
                                return Ok(l25);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                        l21 = s_i32_0;
                    } else {
                        'blk_9: {
                            if l19 != 0 {
                                s_i32_0 = l20;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, l6, 1i32, host)?;
                                l26 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                                l4 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                                'blk_11: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l27 = l26;
                                        return Ok(l27);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                                l21 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l11, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, 0i32, host)?;
                'blk_12: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l11, 19u32)?;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l11, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, s_i32_1, l21, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l11, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, l21, host)?;
                            }
                        }
                        l28 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                        'blk_14: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l29 = l28;
                                return Ok(l29);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                        l6 = s_i32_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l11, l21, l2, l5, host)?;
                        l30 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                        l31 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                        l5 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                        l4 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                        'blk_15: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l32 = l31;
                                return Ok(l32);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                        l6 = s_i32_0;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l33 = l4;
    l34 = 1i32;
    l35 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l33)?;
    ops::i32_store8(vm, 0, l36, 4u32, l34)?;
    ops::i32_store(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_82ad2bf3cf24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l2;
    l5 = 1116333i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = 1116304i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l3;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            l19 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l24 = l3;
                            l25 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                            l26 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, l24)?;
                            ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                            ops::i32_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = l4;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, l28)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            l31 = l30;
                            return Ok(l31);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l4 = s_i32_0;
                } else {
                }
            }
            l32 = 1116333i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l36 = s_i32_2;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 16u32, l35)?;
            l37 = 1116304i64;
            l38 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_3;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, l36, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l41 = l3;
                    l42 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    l46 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                    l48 = l47;
                    return Ok(l48);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l22 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l49 = l3;
            l50 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l51, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l51, 24u32, 5937265352018960485i64)?;
            ops::i64_store(vm, 0, l51, 32u32, 7449363159240897581i64)?;
            ops::i32_store8(vm, 0, l51, 40u32, 101i32)?;
            ops::i32_store8(vm, 0, l51, 41u32, 76i32)?;
            ops::i32_store8(vm, 0, l51, 42u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l52 = s_i32_1;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l52, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l52, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l52, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l52, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l52, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l51, l52, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l49)?;
            ops::i32_store8(vm, 0, l54, 4u32, l50)?;
            ops::i32_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            l56 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i32_store(vm, 0, l57, 4u32, l56)?;
            l58 = l57;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, l1, l22, l4, host)?;
    l59 = s_i32_0;
    l60 = l59;
    l61 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, l60)?;
    ops::i32_store(vm, 0, l62, 4u32, l61)?;
    l63 = l62;
    vm.deduct_1(host)?;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_8ffac9a73fdf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
    let mut l65: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l2;
    l5 = 1116304i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l9, 16u32, l8)?;
    l10 = 1116039i64;
    l11 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l12 = s_i32_2;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l9, l12, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l3;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            l19 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 4u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l24 = l3;
                            l25 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                            l26 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, l24)?;
                            ops::i32_store8(vm, 0, l27, 4u32, l25)?;
                            ops::i32_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = l4;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, l28)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            l31 = l30;
                            return Ok(l31);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l4 = s_i32_0;
                } else {
                }
            }
            l32 = 1116304i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l36 = s_i32_2;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 16u32, l35)?;
            l37 = 1116039i64;
            l38 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_3;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, l36, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l41 = l3;
                    l42 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    l46 = l4;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l47, 4u32, l46)?;
                    l48 = l47;
                    return Ok(l48);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l22 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l49 = l3;
            l50 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l51, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l51, 24u32, 5504919787791392869i64)?;
            ops::i64_store(vm, 0, l51, 32u32, 5571869006667674669i64)?;
            ops::i32_store8(vm, 0, l51, 40u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l52 = s_i32_1;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 7310593875233369955i64)?;
            ops::i64_store(vm, 0, l52, 24u32, 8320773185300144242i64)?;
            ops::i64_store(vm, 0, l52, 32u32, 8097879392240100724i64)?;
            ops::i64_store(vm, 0, l52, 40u32, 7526482966033408104i64)?;
            ops::i32_store8(vm, 0, l52, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l52, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l51, l52, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l49)?;
            ops::i32_store8(vm, 0, l54, 4u32, l50)?;
            ops::i32_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            l56 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i32_store(vm, 0, l57, 4u32, l56)?;
            l58 = l57;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, l1, l22, l4, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l60 = l59;
            l61 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l62 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l62, 0u32, l60)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            l63 = l62;
            return Ok(l63);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
    l64 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
    l65 = ops::i64_extend_i32_u(s_i32_0);
    vm.deduct_1(host)?;
    'blk_8: {
        if ops::i64_ge_u(l65, 2i64) != 0 {
            l66 = 1114112i64;
            l67 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_2;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l64, 0i64, l68, host)?;
            l69 = 1116039i64;
            l70 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l71 = s_i32_1;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l71, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l72 = 1114112i64;
                    l73 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l74 = s_i32_2;
                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l64, ops::i64_sub(l65, 1i64), l74, host)?;
                    l75 = 1116040i64;
                    l76 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_1;
                    ops::i64_store(vm, 0, l77, 0u32, l75)?;
                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l77, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l64, host)?;
        }
    }
    l78 = s_i32_0;
    'blk_11: {
        if ops::i32_eqz(l78) != 0 {
            l79 = l3;
            l80 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l81, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l81, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l81, 32u32, 2338616625292667236i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 45i32, host)?;
            l82 = s_i32_1;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 29i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 29i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 8030604369593581911i64)?;
            ops::i32_store8(vm, 0, l82, 40u32, 103i32)?;
            ops::i32_store8(vm, 0, l82, 41u32, 114i32)?;
            ops::i32_store8(vm, 0, l82, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l82, 43u32, 109i32)?;
            ops::i32_store8(vm, 0, l82, 44u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l81, l82, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 34i32, host)?;
            l83 = s_i32_1;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 18i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 18i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l83, 16u32, 3977304304081126440i64)?;
            ops::i64_store(vm, 0, l83, 24u32, 3618977790743031342i64)?;
            ops::i32_store8(vm, 0, l83, 32u32, 56i32)?;
            ops::i32_store8(vm, 0, l83, 33u32, 41i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l83, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l79)?;
            ops::i32_store8(vm, 0, l85, 4u32, l80)?;
            ops::i32_store(vm, 0, l85, 8u32, l84)?;
            l86 = l85;
            l87 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l88 = s_i32_0;
            ops::i32_store(vm, 0, l88, 0u32, l86)?;
            ops::i32_store(vm, 0, l88, 4u32, l87)?;
            l89 = l88;
            return Ok(l89);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l3, l64, host)?;
    l90 = s_i32_0;
    l91 = l90;
    l92 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, l91)?;
    ops::i32_store(vm, 0, l93, 4u32, l92)?;
    l94 = l93;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_f980e7fe3664(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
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
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l18, host)?;
    l19 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l19, 517i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l19, 518i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = 0i32;
            l21 = 0i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            l25 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l20)?;
            ops::i32_store(vm, 0, l30, 4u32, l27)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(l31);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l19, 203i32) != 0 {
            l32 = ops::i64_add(l1, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l32, l2)) != 0 {
                        break 'blk_5;
                    }
                    l33 = 1114112i64;
                    l34 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l35 = s_i32_2;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l32, l35, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 204i32) != 0 {
                            l36 = 0i32;
                            l37 = 0i64;
                            l38 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l39 = s_i32_0;
                            ops::i64_store(vm, 0, l39, 0u32, l37)?;
                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                            l40 = l39;
                            l41 = ops::i64_add(l32, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, l40)?;
                            ops::i64_store(vm, 0, l42, 8u32, l41)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                            l45 = l44;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, l36)?;
                            ops::i32_store(vm, 0, l46, 4u32, l43)?;
                            ops::i32_store(vm, 0, l46, 8u32, l45)?;
                            l47 = l46;
                            return Ok(l47);
                        } else {
                        }
                    }
                    l32 = ops::i64_add(l32, 1i64);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l48 = 2i32;
            l49 = 0i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            l53 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l56, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l56, 24u32, 3329057541406802976i64)?;
            ops::i64_store(vm, 0, l56, 32u32, 2320532699852522542i64)?;
            ops::i64_store(vm, 0, l56, 40u32, 7214900135215393122i64)?;
            ops::i64_store(vm, 0, l56, 48u32, 7881706605830567009i64)?;
            ops::i32_store8(vm, 0, l56, 56u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l56, host)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l48)?;
            ops::i32_store(vm, 0, l58, 4u32, l55)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            return Ok(l59);
        } else {
        }
    }
    l60 = 0i32;
    l61 = 0i32;
    'blk_8: {
        if ops::i32_eq(l19, 260i32) != 0 {
            l60 = 260i32;
            l61 = 261i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l19, 6i32) != 0 {
                    l60 = 6i32;
                    l61 = 7i32;
                } else {
                    'blk_10: {
                        if ops::i32_eq(l19, 310i32) != 0 {
                            l60 = 310i32;
                            l61 = 311i32;
                        } else {
                            'blk_11: {
                                if ops::i32_eq(l19, 559i32) != 0 {
                                    l60 = 559i32;
                                    l61 = 560i32;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l19, 2215i32) != 0 {
                                            l60 = 2215i32;
                                            l61 = 2216i32;
                                        } else {
                                            'blk_13: {
                                                if ops::i32_eq(l19, 511i32) != 0 {
                                                    l60 = 511i32;
                                                    l61 = 512i32;
                                                } else {
                                                    'blk_14: {
                                                        if ops::i32_eq(l19, 390i32) != 0 {
                                                            l60 = 390i32;
                                                            l61 = 391i32;
                                                        } else {
                                                            'blk_15: {
                                                                if ops::i32_eq(l19, 393i32) != 0 {
                                                                    l60 = 393i32;
                                                                    l61 = 394i32;
                                                                } else {
                                                                    'blk_16: {
                                                                        if ops::i32_eq(l19, 395i32) != 0 {
                                                                            l60 = 395i32;
                                                                            l61 = 396i32;
                                                                        } else {
                                                                            l62 = 1i32;
                                                                            l63 = 0i64;
                                                                            l64 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l65 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l65, 0u32, l63)?;
                                                                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                                                            l66 = l65;
                                                                            l67 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l68 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l68, 0u32, l66)?;
                                                                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                                                            l69 = l68;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l70 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                                                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                                                                            vm.deduct_1(host)?;
                                                                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                                                            l71 = l70;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                            l72 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l72, 0u32, l62)?;
                                                                            ops::i32_store(vm, 0, l72, 4u32, l69)?;
                                                                            ops::i32_store(vm, 0, l72, 8u32, l71)?;
                                                                            l73 = l72;
                                                                            return Ok(l73);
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
    l74 = 1i64;
    l75 = ops::i64_add(l1, 1i64);
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l75, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l74, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            l76 = 1114112i64;
            l77 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l78 = s_i32_2;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l75, l78, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l79 = s_i32_0;
            'blk_20: {
                if ops::i32_eq(l79, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l79, 2239i32);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l80 = ops::i64_add(l75, 1i64);
                    'blk_22: {
                        if ops::i32_eq(l79, 2239i32) != 0 {
                            'blk_23: {
                                if ops::i64_lt_u(l80, l2) != 0 {
                                    l81 = 1114112i64;
                                    l82 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l83 = s_i32_2;
                                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l80, l83, host)?;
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
                            l75 = ops::i64_add(l75, 3i64);
                        } else {
                            l75 = ops::i64_add(l75, 2i64);
                        }
                    }
                    'blk_25: {
                        if ops::i64_gt_u(l75, l2) != 0 {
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 35i32)?;
                            ops::i32_store(vm, 0, l92, 8u32, 35i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l92, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l92, 24u32, 2334395545444115744i64)?;
                            ops::i64_store(vm, 0, l92, 32u32, 7358993273063698025i64)?;
                            ops::i64_store(vm, 0, l92, 40u32, 7022836284501352818i64)?;
                            ops::i32_store8(vm, 0, l92, 48u32, 108i32)?;
                            ops::i32_store8(vm, 0, l92, 49u32, 117i32)?;
                            ops::i32_store8(vm, 0, l92, 50u32, 101i32)?;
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
                } else {
                    'blk_26: {
                        if ops::i32_eq(l79, 260i32) != 0 {
                            'blk_27: {
                                if ops::i32_eq(l60, 260i32) != 0 {
                                    l96 = 2i32;
                                    l97 = 0i64;
                                    l98 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                    l100 = l99;
                                    l101 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, l100)?;
                                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                                    l103 = l102;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l104, 16u32, 7309449274987998805i64)?;
                                    ops::i64_store(vm, 0, l104, 24u32, 3474019277248667748i64)?;
                                    ops::i64_store(vm, 0, l104, 32u32, 2334382385932429600i64)?;
                                    ops::i32_store8(vm, 0, l104, 40u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l104, 41u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l104, 42u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l104, 43u32, 101i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l105 = s_i32_1;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l105, 16u32, 8461244959900328306i64)?;
                                    ops::i32_store8(vm, 0, l105, 24u32, 101i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l104, l105, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l106 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l107, 4u32, l103)?;
                                    ops::i32_store(vm, 0, l107, 8u32, l106)?;
                                    l108 = l107;
                                    return Ok(l108);
                                } else {
                                }
                            }
                            l109 = ops::i64_add(l75, 1i64);
                            l110 = 0i32;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l109, l2)) != 0 {
                                        break 'blk_28;
                                    }
                                    l111 = 1114112i64;
                                    l112 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l113 = s_i32_2;
                                    ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                    ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l109, l113, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l114 = s_i32_0;
                                    'blk_30: {
                                        if ops::i32_eq(l114, 255i32) != 0 {
                                            l109 = ops::i64_add(l109, 2i64);
                                        } else {
                                            'blk_31: {
                                                if ops::i32_eq(l114, 261i32) != 0 {
                                                    l109 = ops::i64_add(l109, 1i64);
                                                    l110 = 1i32;
                                                    break 'blk_28;
                                                } else {
                                                    l109 = ops::i64_add(l109, 1i64);
                                                }
                                            }
                                        }
                                    }
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            'blk_32: {
                                if ops::i32_eqz(l110) != 0 {
                                    l115 = 2i32;
                                    l116 = 0i64;
                                    l117 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i64_store(vm, 0, l118, 0u32, l116)?;
                                    ops::i64_store(vm, 0, l118, 8u32, l117)?;
                                    l119 = l118;
                                    l120 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store(vm, 0, l121, 0u32, l119)?;
                                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                    ops::i32_store(vm, 0, l123, 4u32, 28i32)?;
                                    ops::i32_store(vm, 0, l123, 8u32, 28i32)?;
                                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l123, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l123, 24u32, 2334102057711398432i64)?;
                                    ops::i64_store(vm, 0, l123, 32u32, 3327650184000725828i64)?;
                                    ops::i32_store8(vm, 0, l123, 40u32, 68i32)?;
                                    ops::i32_store8(vm, 0, l123, 41u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l123, 42u32, 32i32)?;
                                    ops::i32_store8(vm, 0, l123, 43u32, 50i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                                    l124 = s_i32_1;
                                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                    ops::i32_store(vm, 0, l124, 4u32, 10i32)?;
                                    ops::i32_store(vm, 0, l124, 8u32, 10i32)?;
                                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l124, 16u32, 8243122689105998134i64)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l124, 24u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l124, 25u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l123, l124, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    l125 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l126 = s_i32_0;
                                    ops::i32_store(vm, 0, l126, 0u32, l115)?;
                                    ops::i32_store(vm, 0, l126, 4u32, l122)?;
                                    ops::i32_store(vm, 0, l126, 8u32, l125)?;
                                    l127 = l126;
                                    return Ok(l127);
                                } else {
                                }
                            }
                            l75 = l109;
                        } else {
                            'blk_33: {
                                if ops::i32_eq(l79, l60) != 0 {
                                    l74 = ops::i64_add(l74, 1i64);
                                } else {
                                    'blk_34: {
                                        if ops::i32_eq(l79, l61) != 0 {
                                            l74 = ops::i64_sub(l74, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l75 = ops::i64_add(l75, 1i64);
                        }
                    }
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_35: {
        if ops::i64_gt_u(l74, 0i64) != 0 {
            l128 = 2i32;
            l129 = 0i64;
            l130 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l131 = s_i32_0;
            ops::i64_store(vm, 0, l131, 0u32, l129)?;
            ops::i64_store(vm, 0, l131, 8u32, l130)?;
            l132 = l131;
            l133 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, l132)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l134, 8u32, l133)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l136, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l136, 24u32, 2334102027345487392i64)?;
            ops::i64_store(vm, 0, l136, 32u32, 8026294581038178678i64)?;
            ops::i32_store8(vm, 0, l136, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l136, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l136, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l136, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l136, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l136, 45u32, 101i32)?;
            ops::i32_store8(vm, 0, l136, 46u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l136, host)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, l128)?;
            ops::i32_store(vm, 0, l138, 4u32, l135)?;
            ops::i32_store(vm, 0, l138, 8u32, l137)?;
            l139 = l138;
            return Ok(l139);
        } else {
        }
    }
    l140 = 0i32;
    l141 = 0i64;
    l142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i64_store(vm, 0, l143, 0u32, l141)?;
    ops::i64_store(vm, 0, l143, 8u32, l142)?;
    l144 = l143;
    l145 = l75;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l146 = s_i32_0;
    ops::i32_store(vm, 0, l146, 0u32, l144)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l146, 8u32, l145)?;
    l147 = l146;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l148 = s_i32_0;
    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
    ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
    l149 = l148;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l150 = s_i32_0;
    ops::i32_store(vm, 0, l150, 0u32, l140)?;
    ops::i32_store(vm, 0, l150, 4u32, l147)?;
    ops::i32_store(vm, 0, l150, 8u32, l149)?;
    l151 = l150;
    return Ok(l151);
    }

    #[inline(never)]
    pub fn f_5cae3ca4b192(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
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
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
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
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = l4;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 49i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 8319108854100224288i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 2338340626399456873i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l11, 48u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store8(vm, 0, l13, 4u32, l7)?;
            ops::i32_store(vm, 0, l13, 8u32, l9)?;
            ops::i64_store(vm, 0, l13, 16u32, l10)?;
            ops::i32_store(vm, 0, l13, 24u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_3;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, l17, host)?;
    l18 = 1114370i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l4;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l22)?;
            ops::i32_store8(vm, 0, l28, 4u32, l23)?;
            ops::i32_store(vm, 0, l28, 8u32, l25)?;
            ops::i64_store(vm, 0, l28, 16u32, l26)?;
            ops::i32_store(vm, 0, l28, 24u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l30 = l4;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            l34 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 3611996045403299955i64)?;
            ops::i64_store(vm, 0, l35, 40u32, 3611996045634844725i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l36, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 7881706585693632821i64)?;
            ops::i32_store8(vm, 0, l36, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l36, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l36, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l36, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l36, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l35, l36, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 7308895112555032419i64)?;
            ops::i32_store8(vm, 0, l37, 24u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l37, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l30)?;
            ops::i32_store8(vm, 0, l39, 4u32, l31)?;
            ops::i32_store(vm, 0, l39, 8u32, l33)?;
            ops::i64_store(vm, 0, l39, 16u32, l34)?;
            ops::i32_store(vm, 0, l39, 24u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l5, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l5, l3, 1i32, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l42 = l41;
            return Ok(l42);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, 0i64, host)?;
    l43 = s_i32_0;
    l44 = l43;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l45 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            'blk_6: {
                if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l46 = l4;
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    l50 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 8746398594471190892i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 7310021098310300192i64)?;
                    ops::i32_store8(vm, 0, l51, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l51, 33u32, 32i32)?;
                    ops::i32_store8(vm, 0, l51, 34u32, 97i32)?;
                    ops::i32_store8(vm, 0, l51, 35u32, 32i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l52 = s_i32_1;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l52, 16u32, 6566359772972345715i64)?;
                    ops::i32_store8(vm, 0, l52, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l52, 25u32, 116i32)?;
                    ops::i32_store8(vm, 0, l52, 26u32, 114i32)?;
                    ops::i32_store8(vm, 0, l52, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l52, 28u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l51, l52, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 27i32, host)?;
                    l53 = s_i32_1;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 11i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 11i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7887324063362735463i64)?;
                    ops::i32_store8(vm, 0, l53, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l53, 25u32, 110i32)?;
                    ops::i32_store8(vm, 0, l53, 26u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l53, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l55, 4u32, l47)?;
                    ops::i32_store(vm, 0, l55, 8u32, l49)?;
                    ops::i64_store(vm, 0, l55, 16u32, l50)?;
                    ops::i32_store(vm, 0, l55, 24u32, l54)?;
                    l56 = l55;
                    return Ok(l56);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l44, 8u32)?;
            l57 = s_i32_0;
            l58 = l4;
            l59 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            l62 = l2;
            vm.deduct_1(host)?;
            l63 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l58)?;
            ops::i32_store8(vm, 0, l64, 4u32, l59)?;
            ops::i32_store(vm, 0, l64, 8u32, l61)?;
            ops::i64_store(vm, 0, l64, 16u32, l62)?;
            ops::i32_store(vm, 0, l64, 24u32, l63)?;
            l65 = l64;
            return Ok(l65);
        }
    }
    l66 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l41, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l5 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_7: {
        if ops::i64_ge_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l67 = l4;
            vm.deduct_1(host)?;
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            l70 = l69;
            l71 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l72, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l72, 24u32, 3330470413848495136i64)?;
            ops::i64_store(vm, 0, l72, 32u32, 2321945572294214702i64)?;
            ops::i64_store(vm, 0, l72, 40u32, 7310579615589884272i64)?;
            ops::i32_store8(vm, 0, l72, 48u32, 114i32)?;
            ops::i32_store8(vm, 0, l72, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l72, 50u32, 105i32)?;
            ops::i32_store8(vm, 0, l72, 51u32, 110i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l73 = s_i32_1;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 7022007265769122848i64)?;
            ops::i32_store8(vm, 0, l73, 24u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l72, l73, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l67)?;
            ops::i32_store8(vm, 0, l75, 4u32, l68)?;
            ops::i32_store(vm, 0, l75, 8u32, l70)?;
            ops::i64_store(vm, 0, l75, 16u32, l71)?;
            ops::i32_store(vm, 0, l75, 24u32, l74)?;
            l76 = l75;
            return Ok(l76);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l77 = 1114112i64;
    l78 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l79 = s_i32_3;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l5, l79, host)?;
    l80 = 1114371i64;
    l81 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l82 = s_i32_2;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l4, s_i32_1, l82, host)?;
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l83, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l84 = l4;
            l85 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            l87 = l86;
            l88 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
            l89 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l84)?;
            ops::i32_store8(vm, 0, l90, 4u32, l85)?;
            ops::i32_store(vm, 0, l90, 8u32, l87)?;
            ops::i64_store(vm, 0, l90, 16u32, l88)?;
            ops::i32_store(vm, 0, l90, 24u32, l89)?;
            l91 = l90;
            return Ok(l91);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 5u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l92 = l4;
            l93 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            l96 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
            ops::i32_store(vm, 0, l97, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l97, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l97, 16u32, 8746398594471190892i64)?;
            ops::i64_store(vm, 0, l97, 24u32, 7310021098310300192i64)?;
            ops::i64_store(vm, 0, l97, 32u32, 7814980523677524083i64)?;
            ops::i64_store(vm, 0, l97, 40u32, 8312273157258944633i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l98 = s_i32_1;
            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
            ops::i32_store(vm, 0, l98, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l98, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l98, 16u32, 6998696519749169780i64)?;
            ops::i32_store8(vm, 0, l98, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l98, 25u32, 103i32)?;
            ops::i32_store8(vm, 0, l98, 26u32, 117i32)?;
            ops::i32_store8(vm, 0, l98, 27u32, 109i32)?;
            ops::i32_store8(vm, 0, l98, 28u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l97, l98, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l99 = s_i32_1;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 16i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 16i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l99, 16u32, 8245922028362691694i64)?;
            ops::i64_store(vm, 0, l99, 24u32, 4122256148613308517i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l99, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l100 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l92)?;
            ops::i32_store8(vm, 0, l101, 4u32, l93)?;
            ops::i32_store(vm, 0, l101, 8u32, l95)?;
            ops::i64_store(vm, 0, l101, 16u32, l96)?;
            ops::i32_store(vm, 0, l101, 24u32, l100)?;
            l102 = l101;
            return Ok(l102);
        } else {
        }
    }
    l103 = ops::i64_add(l5, 1i64);
    l104 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            l105 = 1114112i64;
            l106 = 0i64;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_2;
            ops::i64_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l66, ops::i64_sub(ops::i64_extend_i32_u(s_i32_1), 1i64), l107, host)?;
            l108 = s_i32_0;
            l109 = 10i64;
            l110 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_2;
            ops::i64_store(vm, 0, l111, 0u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l4, l108, l111, host)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 4u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l113 = l4;
                    l114 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    l116 = l115;
                    l117 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 8u32)?;
                    l118 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, l113)?;
                    ops::i32_store8(vm, 0, l119, 4u32, l114)?;
                    ops::i32_store(vm, 0, l119, 8u32, l116)?;
                    ops::i64_store(vm, 0, l119, 16u32, l117)?;
                    ops::i32_store(vm, 0, l119, 24u32, l118)?;
                    l120 = l119;
                    return Ok(l120);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l112, 5u32)?;
            l104 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l121 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l121, l66, host)?;
    vm.deduct_1(host)?;
    'blk_12: {
        if ops::i32_eqz(l104) != 0 {
            l122 = 10i64;
            l123 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_1;
            ops::i64_store(vm, 0, l124, 0u32, l122)?;
            ops::i64_store(vm, 0, l124, 8u32, l123)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l121, l124, host)?;
        } else {
        }
    }
    l125 = l4;
    l126 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l121, host)?;
    l127 = s_i32_0;
    l128 = l103;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    l130 = l129;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, l125)?;
    ops::i32_store8(vm, 0, l131, 4u32, l126)?;
    ops::i32_store(vm, 0, l131, 8u32, l127)?;
    ops::i64_store(vm, 0, l131, 16u32, l128)?;
    ops::i32_store(vm, 0, l131, 24u32, l130)?;
    l132 = l131;
    return Ok(l132);
    }

    #[inline(never)]
    pub fn f_ec27628a724b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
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
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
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
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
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
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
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
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l6 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l7 = l5;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 8675375877332951414i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 7957695011165139568i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store8(vm, 0, l14, 4u32, l8)?;
            ops::i32_store(vm, 0, l14, 8u32, l10)?;
            ops::i64_store(vm, 0, l14, 16u32, l11)?;
            ops::i32_store(vm, 0, l14, 24u32, l13)?;
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l6, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l21 = s_i32_0;
            l22 = l1;
            l23 = l6;
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l24 = s_i64_0;
            'blk_3: {
                if ops::i64_le_u(l23, l24) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l24, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l25 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l22, l23, l24, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    s_i32_0 = l27;
                } else {
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    l33 = s_i32_0;
                    l34 = l5;
                    l35 = 1i32;
                    l36 = l33;
                    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
                    l37 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l40, 4u32, l35)?;
                    ops::i32_store(vm, 0, l40, 8u32, l36)?;
                    ops::i64_store(vm, 0, l40, 16u32, l37)?;
                    ops::i32_store(vm, 0, l40, 24u32, l39)?;
                    l41 = l40;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l41));
                } else {
                    l42 = l5;
                    l43 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l47, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l47, 24u32, 8511913682519814758i64)?;
                    ops::i64_store(vm, 0, l47, 32u32, 7596573254445526113i64)?;
                    ops::i32_store8(vm, 0, l47, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l47, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l47, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l42)?;
                    ops::i32_store8(vm, 0, l49, 4u32, l43)?;
                    ops::i32_store(vm, 0, l49, 8u32, l45)?;
                    ops::i64_store(vm, 0, l49, 16u32, l46)?;
                    ops::i32_store(vm, 0, l49, 24u32, l48)?;
                    l50 = l49;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                    l51 = s_i32_0;
                    l52 = l5;
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    l56 = l2;
                    l57 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l52)?;
                    ops::i32_store8(vm, 0, l58, 4u32, l53)?;
                    ops::i32_store(vm, 0, l58, 8u32, l55)?;
                    ops::i64_store(vm, 0, l58, 16u32, l56)?;
                    ops::i32_store(vm, 0, l58, 24u32, l57)?;
                    l59 = l58;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l59));
                } else {
                }
            }
        }
    }
    vm.deduct_1(host)?;
    l60 = 1114652i64;
    l61 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l62 = s_i32_2;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l19, l62, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 4u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l64 = l5;
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            l68 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l63, 8u32)?;
            l69 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, l64)?;
            ops::i32_store8(vm, 0, l70, 4u32, l65)?;
            ops::i32_store(vm, 0, l70, 8u32, l67)?;
            ops::i64_store(vm, 0, l70, 16u32, l68)?;
            ops::i32_store(vm, 0, l70, 24u32, l69)?;
            l71 = l70;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 5u32)?;
    l72 = s_i32_0;
    l73 = 0i32;
    'blk_8: {
        if ops::i32_eqz(l72) != 0 {
            l74 = 1114388i64;
            l75 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_2;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l19, l76, host)?;
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l78 = l5;
                    l79 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    l82 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l78)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l79)?;
                    ops::i32_store(vm, 0, l84, 8u32, l81)?;
                    ops::i64_store(vm, 0, l84, 16u32, l82)?;
                    ops::i32_store(vm, 0, l84, 24u32, l83)?;
                    l85 = l84;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 5u32)?;
            l72 = s_i32_0;
            l73 = 1i32;
        } else {
        }
    }
    'blk_10: {
        if l72 != 0 {
            let __t0 = l5;
            let __t1 = l1;
            let __t2 = l2;
            let __t3 = l6;
            let __t4 = l73;
            let __t5 = l3;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3, __t4, __t5);
        } else {
        }
    }
    l86 = 1114509i64;
    l87 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l88 = s_i32_2;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l19, l88, host)?;
    l89 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l90 = l5;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            l94 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l89, 8u32)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, l90)?;
            ops::i32_store8(vm, 0, l96, 4u32, l91)?;
            ops::i32_store(vm, 0, l96, 8u32, l93)?;
            ops::i64_store(vm, 0, l96, 16u32, l94)?;
            ops::i32_store(vm, 0, l96, 24u32, l95)?;
            l97 = l96;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l97));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 5u32)?;
    l98 = s_i32_0;
    'blk_12: {
        if ops::i32_eqz(l98) != 0 {
            l99 = 1114673i64;
            vm.deduct_1(host)?;
            l100 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l101 = s_i32_2;
            ops::i64_store(vm, 0, l101, 0u32, l99)?;
            ops::i64_store(vm, 0, l101, 8u32, l100)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l19, l101, host)?;
            l102 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l103 = l5;
                    l104 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                    l106 = l105;
                    l107 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l102, 8u32)?;
                    l108 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l109 = s_i32_0;
                    ops::i32_store(vm, 0, l109, 0u32, l103)?;
                    ops::i32_store8(vm, 0, l109, 4u32, l104)?;
                    ops::i32_store(vm, 0, l109, 8u32, l106)?;
                    ops::i64_store(vm, 0, l109, 16u32, l107)?;
                    ops::i32_store(vm, 0, l109, 24u32, l108)?;
                    l110 = l109;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l110));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 5u32)?;
            l98 = s_i32_0;
        } else {
        }
    }
    'blk_14: {
        if l98 != 0 {
            vm.deduct_1(host)?;
            let __t6 = l5;
            let __t7 = l1;
            let __t8 = l2;
            let __t9 = l6;
            let __t10 = l3;
            let __t11 = l4;
            return dispatch.tail_step_p_i32_i32_i64_i64_i32_i32_ret_i32(c_map, 9usize, __t6, __t7, __t8, __t9, __t10, __t11);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l111 = 1114368i64;
    l112 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l113 = s_i32_2;
    ops::i64_store(vm, 0, l113, 0u32, l111)?;
    ops::i64_store(vm, 0, l113, 8u32, l112)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l19, l113, host)?;
    l114 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l114, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 4u32)?;
    'blk_15: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l115 = l5;
            l116 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            l118 = l117;
            l119 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l114, 8u32)?;
            l120 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, l115)?;
            ops::i32_store8(vm, 0, l121, 4u32, l116)?;
            ops::i32_store(vm, 0, l121, 8u32, l118)?;
            ops::i64_store(vm, 0, l121, 16u32, l119)?;
            ops::i32_store(vm, 0, l121, 24u32, l120)?;
            l122 = l121;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l122));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 10usize, l5, l1, l6, l3, host)?;
            l123 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l123, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l124 = l123;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l124));
                } else {
                }
            }
            l125 = l5;
            l126 = 1i32;
            l127 = 1114376i64;
            l128 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l129 = s_i32_0;
            ops::i64_store(vm, 0, l129, 0u32, l127)?;
            ops::i64_store(vm, 0, l129, 8u32, l128)?;
            s_i32_1 = ops::i32_load(vm, 0, l123, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l129, s_i32_1, host)?;
            l130 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l123, 16u32)?;
            l131 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            l133 = l132;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, l125)?;
            ops::i32_store8(vm, 0, l134, 4u32, l126)?;
            ops::i32_store(vm, 0, l134, 8u32, l130)?;
            ops::i64_store(vm, 0, l134, 16u32, l131)?;
            ops::i32_store(vm, 0, l134, 24u32, l133)?;
            l135 = l134;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l135));
        } else {
        }
    }
    l136 = l5;
    l137 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    l139 = l138;
    l140 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 59i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 43i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 43i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l141, 16u32, 8245933071047814741i64)?;
    ops::i64_store(vm, 0, l141, 24u32, 8461244959899805044i64)?;
    ops::i64_store(vm, 0, l141, 32u32, 8315178114391285861i64)?;
    ops::i64_store(vm, 0, l141, 40u32, 2336920844664531315i64)?;
    ops::i64_store(vm, 0, l141, 48u32, 7887319652481655620i64)?;
    ops::i32_store8(vm, 0, l141, 56u32, 101i32)?;
    ops::i32_store8(vm, 0, l141, 57u32, 110i32)?;
    ops::i32_store8(vm, 0, l141, 58u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l141, host)?;
    l142 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l143 = s_i32_0;
    ops::i32_store(vm, 0, l143, 0u32, l136)?;
    ops::i32_store8(vm, 0, l143, 4u32, l137)?;
    ops::i32_store(vm, 0, l143, 8u32, l139)?;
    ops::i64_store(vm, 0, l143, 16u32, l140)?;
    ops::i32_store(vm, 0, l143, 24u32, l142)?;
    l144 = l143;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l144));
    }

    #[inline(never)]
    pub fn f_ec27628a724b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ec27628a724b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_382bd9bf3bc3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l7 = l0;
    l8 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), l2), host)?;
    l9 = s_i32_0;
    l10 = l2;
    l11 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l12 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l12)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l1, l10, host)?;
            l10 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l10, l12) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l10, l15, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 48i32, host)?;
                    l17 = s_i32_3;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l17, 16u32, 8532478939210215246i64)?;
                    ops::i64_store(vm, 0, l17, 24u32, 8243124909658808421i64)?;
                    ops::i64_store(vm, 0, l17, 32u32, 8391736016636110196i64)?;
                    ops::i64_store(vm, 0, l17, 40u32, 7142834830620061289i64)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l18 = s_i32_4;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l18, 16u32, 8462094514329837928i64)?;
                    ops::i32_store8(vm, 0, l18, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l18, 25u32, 100i32)?;
                    ops::i32_store8(vm, 0, l18, 26u32, 32i32)?;
                    ops::i32_store8(vm, 0, l18, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l18, 28u32, 110i32)?;
                    ops::i32_store8(vm, 0, l18, 29u32, 32i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 37i32, host)?;
                    l19 = s_i32_4;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 21i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 21i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l19, 16u32, 7431059667674167635i64)?;
                    ops::i64_store(vm, 0, l19, 24u32, 7020675452145525106i64)?;
                    ops::i32_store8(vm, 0, l19, 32u32, 112i32)?;
                    ops::i32_store8(vm, 0, l19, 33u32, 115i32)?;
                    ops::i32_store8(vm, 0, l19, 34u32, 104i32)?;
                    ops::i32_store8(vm, 0, l19, 35u32, 111i32)?;
                    ops::i32_store8(vm, 0, l19, 36u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_3, l19, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
                    let __t0 = l7;
                    let __t1 = l8;
                    let __t2 = l10;
                    let __t3 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t0, __t1, __t2, __t3);
                } else {
                }
            }
            'blk_5: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l16, l4, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l20, 8u32)?;
                            let __t4 = l7;
                            let __t5 = l8;
                            let __t6 = l10;
                            let __t7 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6, __t7);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l11 = 1i32;
                            l10 = ops::i64_add(l10, 1i64);
                            break 'blk_1;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l16, host)?;
            l21 = s_i32_0;
            'blk_8: {
                if ops::i32_eq(l21, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l21, 2239i32);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 11usize, l7, l1, l21, l10, l12, l8, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l23 = l22;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l22, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l16, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, s_i32_1, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l9, l16, host)?;
                    l10 = ops::i64_add(l10, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l7, l16, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l24, 8u32)?;
                    let __t8 = l7;
                    let __t9 = l8;
                    let __t10 = l10;
                    let __t11 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t8, __t9, __t10, __t11);
                } else {
                }
            }
            l25 = 1114347i64;
            l26 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l16, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
            'blk_13: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l28, 8u32)?;
                    let __t12 = l7;
                    let __t13 = l8;
                    let __t14 = l10;
                    let __t15 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t12, __t13, __t14, __t15);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 5u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l29 = 1114348i64;
                    l30 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_4;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_382bd9bf3bc3(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l31, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l32 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l33 = l32;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l32, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l32, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l32, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l34 = 1114653i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l16, l36, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
            'blk_16: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l37, 8u32)?;
                    let __t16 = l7;
                    let __t17 = l8;
                    let __t18 = l10;
                    let __t19 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t16, __t17, __t18, __t19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 5u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l38 = 1114654i64;
                    l39 = 0i64;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_4;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_382bd9bf3bc3(vm, dispatch, g_map, c_map, l7, l1, ops::i64_add(l10, 1i64), 1i32, l40, ops::i64_add(l5, 1i64), l8, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l42 = l41;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, l5, host)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l41, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_19: {
                if ops::i32_eq(l21, 270i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 18usize, l7, l1, l10, l12, l5, l8, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l44 = l43;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l45 = 1114380i64;
            l46 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l47 = s_i32_2;
            ops::i64_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l16, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l48, 8u32)?;
                    let __t20 = l7;
                    let __t21 = l8;
                    let __t22 = l10;
                    let __t23 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t20, __t21, __t22, __t23);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i64_i32_ret_i32(vm, c_map, 19usize, l7, l1, l10, l12, l5, l8, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = l49;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                    l8 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l49, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l51 = 1114368i64;
            vm.deduct_1(host)?;
            l52 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l53 = s_i32_2;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l7, l16, l53, host)?;
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 4u32)?;
            'blk_24: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l54, 8u32)?;
                    let __t24 = l7;
                    let __t25 = l8;
                    let __t26 = l10;
                    let __t27 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t24, __t25, __t26, __t27);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 5u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i64_i32_ret_i32(vm, c_map, 20usize, l7, l1, l16, l10, l8, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l56 = l55;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l56));
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l55, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l7, l16, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_3 = ops::i32_load(vm, 0, l57, 8u32)?;
                    let __t28 = l7;
                    let __t29 = l8;
                    let __t30 = l10;
                    let __t31 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t28, __t29, __t30, __t31);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 5u32)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 22usize, l7, l1, l10, l8, 0i32, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_3 = ops::i32_load(vm, 0, l58, 24u32)?;
                            let __t32 = l7;
                            let __t33 = l8;
                            let __t34 = l10;
                            let __t35 = s_i32_3;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t32, __t33, __t34, __t35);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, s_i32_0, 0i64, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                    'blk_30: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                            l60 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l58, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_31: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l60, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l58, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
                            l61 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l58, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, s_i32_1, host)?;
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l58, 16u32)?;
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l21, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_33: {
                        if ops::i32_eq(l21, 6i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l21, 203i32);
                        }
                    }
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l1, l10, host)?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                    'blk_35: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                            l63 = s_i32_0;
                            l64 = l1;
                            l65 = l10;
                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                            l66 = s_i64_0;
                            'blk_36: {
                                if ops::i64_le_u(l65, l66) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l66, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    l67 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 25usize, l64, l65, l66, host)?;
                                    l68 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store8(vm, 0, l69, 0u32, l67)?;
                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                    s_i32_0 = l69;
                                } else {
                                    l70 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                    l72 = l71;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l70)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                    s_i32_0 = l73;
                                }
                            }
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                    l75 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l9, l75, host)?;
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                            'blk_39: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
                                    l76 = s_i32_0;
                                    let __t36 = l7;
                                    let __t37 = l8;
                                    let __t38 = l10;
                                    let __t39 = l76;
                                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t36, __t37, __t38, __t39);
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l9, l16, host)?;
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_40: {
        if l3 != 0 {
            s_i32_0 = ops::i32_eqz(l11);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_41: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l77 = s_i32_3;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l77, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l77, 24u32, 2320817473364116512i64)?;
            ops::i64_store(vm, 0, l77, 32u32, 3761948674454745711i64)?;
            ops::i64_store(vm, 0, l77, 40u32, 2334395605573640241i64)?;
            ops::i32_store8(vm, 0, l77, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l77, 49u32, 111i32)?;
            ops::i32_store8(vm, 0, l77, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l77, 51u32, 116i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l78 = s_i32_4;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l78, 16u32, 7955925892426787169i64)?;
            ops::i32_store8(vm, 0, l78, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l78, 25u32, 68i32)?;
            ops::i32_store8(vm, 0, l78, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l78, 27u32, 32i32)?;
            ops::i32_store8(vm, 0, l78, 28u32, 100i32)?;
            ops::i32_store8(vm, 0, l78, 29u32, 111i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l77, l78, host)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
            l79 = s_i32_4;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l79, 16u32, 99i32)?;
            ops::i32_store8(vm, 0, l79, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l79, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l79, 19u32, 101i32)?;
            ops::i32_store8(vm, 0, l79, 20u32, 110i32)?;
            ops::i32_store8(vm, 0, l79, 21u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_3, l79, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_3, host)?;
            let __t40 = l7;
            let __t41 = l8;
            let __t42 = l10;
            let __t43 = s_i32_3;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t40, __t41, __t42, __t43);
        } else {
        }
    }
    l80 = l7;
    l81 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l9, host)?;
    l82 = s_i32_0;
    l83 = l8;
    l84 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, l80)?;
    ops::i32_store8(vm, 0, l87, 4u32, l81)?;
    ops::i32_store(vm, 0, l87, 8u32, l82)?;
    ops::i32_store(vm, 0, l87, 12u32, l83)?;
    ops::i64_store(vm, 0, l87, 16u32, l84)?;
    ops::i32_store(vm, 0, l87, 24u32, l86)?;
    l88 = l87;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l88));
    }

    #[inline(never)]
    pub fn f_382bd9bf3bc3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, p5: i64, p6: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_382bd9bf3bc3_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_10105dd72a7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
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
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l6 = s_i64_0;
    'blk_1: {
        if l4 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l6, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 262i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l6, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                            l12 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l12, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                            l6 = s_i64_0;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l13 = 1i64;
                                    l6 = ops::i64_add(l6, 1i64);
                                    'blk_6: {
                                        'blk_7: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            'blk_8: {
                                                if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    s_i32_0 = ops::i64_gt_u(l13, 0i64);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_6;
                                            }
                                            l14 = 1114112i64;
                                            l15 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l16 = s_i32_2;
                                            ops::i64_store(vm, 0, l16, 0u32, l14)?;
                                            ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l6, l16, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            l17 = s_i32_0;
                                            'blk_9: {
                                                if ops::i32_eq(l17, 255i32) != 0 {
                                                    l6 = ops::i64_add(l6, 2i64);
                                                } else {
                                                    'blk_10: {
                                                        if ops::i32_eq(l17, 262i32) != 0 {
                                                            l13 = ops::i64_add(l13, 1i64);
                                                        } else {
                                                            'blk_11: {
                                                                if ops::i32_eq(l17, 263i32) != 0 {
                                                                    l13 = ops::i64_sub(l13, 1i64);
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                    l6 = ops::i64_add(l6, 1i64);
                                                }
                                            }
                                            continue 'blk_7;
                                            break 'blk_7;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l6, host)?;
                                    l6 = s_i64_0;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                                    l18 = s_i32_0;
                                    l19 = l0;
                                    l20 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    l22 = l21;
                                    l23 = l2;
                                    l24 = l18;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i32_store(vm, 0, l25, 0u32, l19)?;
                                    ops::i32_store8(vm, 0, l25, 4u32, l20)?;
                                    ops::i32_store(vm, 0, l25, 8u32, l22)?;
                                    ops::i64_store(vm, 0, l25, 16u32, l23)?;
                                    ops::i32_store(vm, 0, l25, 24u32, l24)?;
                                    l26 = l25;
                                    return Ok(l26);
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    'blk_12: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l6, 1i64), host)?;
                            l6 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l6, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    'blk_13: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l28 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    l31 = l0;
                    l32 = 1i32;
                    l33 = l30;
                    s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
                    l34 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l37, 4u32, l32)?;
                    ops::i32_store(vm, 0, l37, 8u32, l33)?;
                    ops::i64_store(vm, 0, l37, 16u32, l34)?;
                    ops::i32_store(vm, 0, l37, 24u32, l36)?;
                    s_i32_0 = l37;
                } else {
                    l38 = l0;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    l42 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l43, 16u32, 2334111957543710293i64)?;
                    ops::i64_store(vm, 0, l43, 24u32, 7594873770396181609i64)?;
                    ops::i64_store(vm, 0, l43, 32u32, 8243107278864020069i64)?;
                    ops::i32_store8(vm, 0, l43, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l43, 41u32, 110i32)?;
                    ops::i32_store8(vm, 0, l43, 42u32, 99i32)?;
                    ops::i32_store8(vm, 0, l43, 43u32, 101i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                    l44 = s_i32_1;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 15i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 15i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l44, 16u32, 7214875747300567328i64)?;
                    ops::i32_store8(vm, 0, l44, 24u32, 111i32)?;
                    ops::i32_store8(vm, 0, l44, 25u32, 99i32)?;
                    ops::i32_store8(vm, 0, l44, 26u32, 117i32)?;
                    ops::i32_store8(vm, 0, l44, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l44, 28u32, 101i32)?;
                    ops::i32_store8(vm, 0, l44, 29u32, 110i32)?;
                    ops::i32_store8(vm, 0, l44, 30u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, l44, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l46, 4u32, l39)?;
                    ops::i32_store(vm, 0, l46, 8u32, l41)?;
                    ops::i64_store(vm, 0, l46, 16u32, l42)?;
                    ops::i32_store(vm, 0, l46, 24u32, l45)?;
                    s_i32_0 = l46;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
            l47 = s_i32_0;
            l48 = l0;
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            l52 = l2;
            l53 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l48)?;
            ops::i32_store8(vm, 0, l54, 4u32, l49)?;
            ops::i32_store(vm, 0, l54, 8u32, l51)?;
            ops::i64_store(vm, 0, l54, 16u32, l52)?;
            ops::i32_store(vm, 0, l54, 24u32, l53)?;
            s_i32_0 = l54;
        }
    }
    l55 = s_i32_0;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_e4df56110ade(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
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
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l3, 1i64), host)?;
    l7 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 310i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l6;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            l15 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l16, 16u32, 7954891196368708946i64)?;
            ops::i64_store(vm, 0, l16, 24u32, 8295751938406113652i64)?;
            ops::i64_store(vm, 0, l16, 32u32, 7599104626777945189i64)?;
            ops::i64_store(vm, 0, l16, 40u32, 7152877709699540338i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l17 = s_i32_1;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 7152892884083094304i64)?;
            ops::i32_store8(vm, 0, l17, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l17, 25u32, 51i32)?;
            ops::i32_store8(vm, 0, l17, 26u32, 49i32)?;
            ops::i32_store8(vm, 0, l17, 27u32, 49i32)?;
            ops::i32_store8(vm, 0, l17, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l17, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 30i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 8007502892198620251i64)?;
            ops::i32_store8(vm, 0, l18, 24u32, 112i32)?;
            ops::i32_store8(vm, 0, l18, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l18, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l18, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l18, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l18, 29u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l11)?;
            ops::i32_store8(vm, 0, l20, 4u32, l12)?;
            ops::i32_store(vm, 0, l20, 8u32, l14)?;
            ops::i64_store(vm, 0, l20, 16u32, l15)?;
            ops::i32_store(vm, 0, l20, 24u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l7, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l23 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l24 = l6;
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    l28 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l29, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l29, 24u32, 6734134239452405860i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l29, 32u32, 8246202458560162080i64)?;
                    ops::i32_store8(vm, 0, l29, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l29, 41u32, 115i32)?;
                    ops::i32_store8(vm, 0, l29, 42u32, 101i32)?;
                    ops::i32_store8(vm, 0, l29, 43u32, 110i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l30, 16u32, 8295751938406113652i64)?;
                    ops::i32_store8(vm, 0, l30, 24u32, 101i32)?;
                    ops::i32_store8(vm, 0, l30, 25u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l29, l30, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l24)?;
                    ops::i32_store8(vm, 0, l32, 4u32, l25)?;
                    ops::i32_store(vm, 0, l32, 8u32, l27)?;
                    ops::i64_store(vm, 0, l32, 16u32, l28)?;
                    ops::i32_store(vm, 0, l32, 24u32, l31)?;
                    l33 = l32;
                    return Ok(l33);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
                    l34 = s_i32_0;
                    l35 = l6;
                    l36 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    l39 = l2;
                    l40 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l35)?;
                    ops::i32_store8(vm, 0, l41, 4u32, l36)?;
                    ops::i32_store(vm, 0, l41, 8u32, l38)?;
                    ops::i64_store(vm, 0, l41, 16u32, l39)?;
                    ops::i32_store(vm, 0, l41, 24u32, l40)?;
                    l42 = l41;
                    vm.deduct_1(host)?;
                    return Ok(l42);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l43 = s_i64_0;
    l44 = ops::i64_sub(l43, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
    l45 = s_i64_0;
    'blk_5: {
        if ops::i64_lt_u(l45, l44) != 0 {
            l46 = 1114112i64;
            l47 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_2;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l45, l48, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 6i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l45, host)?;
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l50 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
                    l45 = s_i64_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            vm.deduct_1(host)?;
                            l51 = l6;
                            l52 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                            l54 = l53;
                            l55 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 28i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 28i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l56, 16u32, 7308623593077498189i64)?;
                            ops::i64_store(vm, 0, l56, 24u32, 7526754601088589924i64)?;
                            ops::i64_store(vm, 0, l56, 32u32, 8246202458560162080i64)?;
                            ops::i32_store8(vm, 0, l56, 40u32, 101i32)?;
                            ops::i32_store8(vm, 0, l56, 41u32, 115i32)?;
                            ops::i32_store8(vm, 0, l56, 42u32, 101i32)?;
                            ops::i32_store8(vm, 0, l56, 43u32, 110i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
                            l57 = s_i32_1;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 15i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 15i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l57, 16u32, 8295751938406113652i64)?;
                            ops::i32_store8(vm, 0, l57, 24u32, 101i32)?;
                            ops::i32_store8(vm, 0, l57, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l57, 26u32, 32i32)?;
                            ops::i32_store8(vm, 0, l57, 27u32, 108i32)?;
                            ops::i32_store8(vm, 0, l57, 28u32, 105i32)?;
                            ops::i32_store8(vm, 0, l57, 29u32, 115i32)?;
                            ops::i32_store8(vm, 0, l57, 30u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l56, l57, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, l51)?;
                            ops::i32_store8(vm, 0, l59, 4u32, l52)?;
                            ops::i32_store(vm, 0, l59, 8u32, l54)?;
                            ops::i64_store(vm, 0, l59, 16u32, l55)?;
                            ops::i32_store(vm, 0, l59, 24u32, l58)?;
                            l60 = l59;
                            return Ok(l60);
                        } else {
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l61 = s_i32_0;
                            l62 = l6;
                            l63 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            l65 = l64;
                            l66 = l2;
                            l67 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, l62)?;
                            ops::i32_store8(vm, 0, l68, 4u32, l63)?;
                            ops::i32_store(vm, 0, l68, 8u32, l65)?;
                            ops::i64_store(vm, 0, l68, 16u32, l66)?;
                            ops::i32_store(vm, 0, l68, 24u32, l67)?;
                            l69 = l68;
                            return Ok(l69);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    'blk_9: {
        if ops::i64_ge_u(l45, l44) != 0 {
            l70 = l6;
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            l74 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l75, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l75, 24u32, 2338615488418245733i64)?;
            ops::i64_store(vm, 0, l75, 32u32, 7575157263497262171i64)?;
            ops::i64_store(vm, 0, l75, 40u32, 8315178114073370734i64)?;
            ops::i32_store8(vm, 0, l75, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l75, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l75, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l75, 51u32, 97i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l76 = s_i32_1;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l76, 16u32, 8387236464176359796i64)?;
            ops::i32_store8(vm, 0, l76, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l76, 25u32, 108i32)?;
            ops::i32_store8(vm, 0, l76, 26u32, 105i32)?;
            ops::i32_store8(vm, 0, l76, 27u32, 115i32)?;
            ops::i32_store8(vm, 0, l76, 28u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l75, l76, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l77 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l70)?;
            ops::i32_store8(vm, 0, l78, 4u32, l71)?;
            ops::i32_store(vm, 0, l78, 8u32, l73)?;
            ops::i64_store(vm, 0, l78, 16u32, l74)?;
            ops::i32_store(vm, 0, l78, 24u32, l77)?;
            l79 = l78;
            return Ok(l79);
        } else {
        }
    }
    l80 = 1114112i64;
    l81 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l82 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l45, l82, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l83 = 1i64;
            l45 = ops::i64_add(l45, 1i64);
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    'blk_13: {
                        if ops::i64_lt_u(l45, l44) != 0 {
                            s_i32_0 = ops::i64_gt_u(l83, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    l84 = 1114112i64;
                    l85 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_2;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l45, l86, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l87 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l87, 255i32) != 0 {
                            l45 = ops::i64_add(l45, 2i64);
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l87, 262i32) != 0 {
                                    l83 = ops::i64_add(l83, 1i64);
                                } else {
                                    'blk_16: {
                                        if ops::i32_eq(l87, 263i32) != 0 {
                                            l83 = ops::i64_sub(l83, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l45 = ops::i64_add(l45, 1i64);
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            l45 = ops::i64_add(l45, 1i64);
        }
    }
    l88 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l90 = s_i32_0;
    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
    l89 = l90;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l45, l44)) != 0 {
                break 'blk_17;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l45, host)?;
            l45 = s_i64_0;
            'blk_19: {
                if ops::i64_ge_u(l45, l44) != 0 {
                    break 'blk_17;
                } else {
                }
            }
            l91 = 1114112i64;
            l92 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l93 = s_i32_2;
            ops::i64_store(vm, 0, l93, 0u32, l91)?;
            ops::i64_store(vm, 0, l93, 8u32, l92)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l45, l93, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 312i32) != 0 {
                    l45 = ops::i64_add(l45, 1i64);
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l45, l4, l5, host)?;
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l94, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 4u32)?;
            'blk_21: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l95 = l94;
                    return Ok(l95);
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l94, 16u32)?;
            l45 = s_i64_0;
            'blk_22: {
                if l5 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l96 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                    'blk_23: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                            l97 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l97, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l94, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            'blk_24: {
                                if ops::i64_eq(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l98 = l6;
                                    l99 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                                    l100 = s_i32_0;
                                    l101 = l43;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    l103 = l102;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                    l104 = s_i32_0;
                                    ops::i32_store(vm, 0, l104, 0u32, l98)?;
                                    ops::i32_store8(vm, 0, l104, 4u32, l99)?;
                                    ops::i32_store(vm, 0, l104, 8u32, l100)?;
                                    ops::i64_store(vm, 0, l104, 16u32, l101)?;
                                    ops::i32_store(vm, 0, l104, 24u32, l103)?;
                                    l105 = l104;
                                    return Ok(l105);
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                            l106 = s_i32_0;
                        }
                    }
                } else {
                    l107 = l6;
                    l108 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l109 = s_i32_0;
                    l110 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                    l112 = l111;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, l107)?;
                    ops::i32_store8(vm, 0, l113, 4u32, l108)?;
                    ops::i32_store(vm, 0, l113, 8u32, l109)?;
                    ops::i64_store(vm, 0, l113, 16u32, l110)?;
                    ops::i32_store(vm, 0, l113, 24u32, l112)?;
                    l114 = l113;
                    return Ok(l114);
                }
            }
            'blk_25: {
                if ops::i32_eqz(l88) != 0 {
                    l88 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 8u32)?;
                    l89 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_26: {
        if ops::i32_eqz(l5) != 0 {
            s_i32_0 = l88;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l115 = l6;
            l116 = 1i32;
            l117 = l89;
            l118 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            l120 = l119;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, l115)?;
            ops::i32_store8(vm, 0, l121, 4u32, l116)?;
            ops::i32_store(vm, 0, l121, 8u32, l117)?;
            ops::i64_store(vm, 0, l121, 16u32, l118)?;
            ops::i32_store(vm, 0, l121, 24u32, l120)?;
            l122 = l121;
            return Ok(l122);
        } else {
        }
    }
    l123 = l6;
    l124 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    l127 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 60i32, host)?;
    l128 = s_i32_0;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 44i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 44i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l128, 16u32, 7521983764430352206i64)?;
    ops::i64_store(vm, 0, l128, 24u32, 8246202458559704681i64)?;
    ops::i64_store(vm, 0, l128, 32u32, 7598805623977112421i64)?;
    ops::i64_store(vm, 0, l128, 40u32, 7236850772546186863i64)?;
    ops::i64_store(vm, 0, l128, 48u32, 3684053639442098464i64)?;
    ops::i32_store8(vm, 0, l128, 56u32, 57i32)?;
    ops::i32_store8(vm, 0, l128, 57u32, 55i32)?;
    ops::i32_store8(vm, 0, l128, 58u32, 32i32)?;
    ops::i32_store8(vm, 0, l128, 59u32, 111i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l129 = s_i32_1;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l129, 16u32, 3546080169821479026i64)?;
    ops::i32_store8(vm, 0, l129, 24u32, 32i32)?;
    ops::i32_store8(vm, 0, l129, 25u32, 108i32)?;
    ops::i32_store8(vm, 0, l129, 26u32, 105i32)?;
    ops::i32_store8(vm, 0, l129, 27u32, 115i32)?;
    ops::i32_store8(vm, 0, l129, 28u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l128, l129, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l130 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, l123)?;
    ops::i32_store8(vm, 0, l131, 4u32, l124)?;
    ops::i32_store(vm, 0, l131, 8u32, l126)?;
    ops::i64_store(vm, 0, l131, 16u32, l127)?;
    ops::i32_store(vm, 0, l131, 24u32, l130)?;
    l132 = l131;
    return Ok(l132);
    }

    #[inline(never)]
    pub fn f_d27ebada3f5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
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
    let mut l43: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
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
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l9 = s_i32_0;
            l10 = l6;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l5;
            l15 = l2;
            l16 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l10)?;
            ops::i32_store8(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l13)?;
            ops::i32_store(vm, 0, l17, 12u32, l14)?;
            ops::i64_store(vm, 0, l17, 16u32, l15)?;
            ops::i32_store(vm, 0, l17, 24u32, l16)?;
            l18 = l17;
            return Ok(l18);
        }
    }
    l19 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l1, s_i64_1, host)?;
    l20 = s_i64_0;
    'blk_2: {
        if ops::i64_lt_u(l20, l3) != 0 {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_3;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l20, l23, host)?;
            l24 = 1114381i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l6, s_i32_1, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l28 = l6;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    l32 = l5;
                    l33 = l2;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l35, 4u32, l29)?;
                    ops::i32_store(vm, 0, l35, 8u32, l31)?;
                    ops::i32_store(vm, 0, l35, 12u32, l32)?;
                    ops::i64_store(vm, 0, l35, 16u32, l33)?;
                    ops::i32_store(vm, 0, l35, 24u32, l34)?;
                    l36 = l35;
                    return Ok(l36);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 5u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 6usize, l6, l1, ops::i64_add(l20, 1i64), l5, 0i32, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                    'blk_5: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l38 = l6;
                            l39 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            l41 = l40;
                            l42 = l5;
                            l43 = l2;
                            s_i32_0 = ops::i32_load(vm, 0, l37, 24u32)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store(vm, 0, l45, 0u32, l38)?;
                            ops::i32_store8(vm, 0, l45, 4u32, l39)?;
                            ops::i32_store(vm, 0, l45, 8u32, l41)?;
                            ops::i32_store(vm, 0, l45, 12u32, l42)?;
                            ops::i64_store(vm, 0, l45, 16u32, l43)?;
                            ops::i32_store(vm, 0, l45, 24u32, l44)?;
                            l46 = l45;
                            return Ok(l46);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                    l47 = s_i32_0;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l47, l5, host)?;
                    l48 = l4;
                    s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                    l49 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l37, 8u32)?;
                    l50 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_1;
                    ops::i64_store(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store(vm, 0, l51, 8u32, l49)?;
                    ops::i32_store(vm, 0, l51, 12u32, l50)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l47, l51, host)?;
                    l52 = l6;
                    l53 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l47, host)?;
                    l56 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l37, 16u32)?;
                    l57 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l52)?;
                    ops::i32_store8(vm, 0, l60, 4u32, l53)?;
                    ops::i32_store(vm, 0, l60, 8u32, l55)?;
                    ops::i32_store(vm, 0, l60, 12u32, l56)?;
                    ops::i64_store(vm, 0, l60, 16u32, l57)?;
                    ops::i32_store(vm, 0, l60, 24u32, l59)?;
                    l61 = l60;
                    return Ok(l61);
                } else {
                }
            }
        } else {
        }
    }
    l62 = l1;
    l63 = l2;
    s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
    l64 = s_i64_0;
    'blk_6: {
        if ops::i64_le_u(l63, l64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
            s_i32_0 = ops::i64_le_u(l64, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l65 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 11usize, l62, l63, l64, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l65)?;
            ops::i32_store(vm, 0, l67, 4u32, l66)?;
            s_i32_0 = l67;
        } else {
            l68 = 0i32;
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
    'blk_8: {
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
    l77 = 1i32;
    l78 = l75;
    vm.deduct_1(host)?;
    l79 = l5;
    s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
    l80 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l76)?;
    ops::i32_store8(vm, 0, l83, 4u32, l77)?;
    ops::i32_store(vm, 0, l83, 8u32, l78)?;
    ops::i32_store(vm, 0, l83, 12u32, l79)?;
    ops::i64_store(vm, 0, l83, 16u32, l80)?;
    ops::i32_store(vm, 0, l83, 24u32, l82)?;
    l84 = l83;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_5aa83fd78840(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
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
    let mut l50: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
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
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l7 = s_i64_0;
    l8 = 0i32;
    'blk_1: {
        if ops::i64_lt_u(l7, l3) != 0 {
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l7, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = l13;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            l14 = s_i32_0;
            l15 = l6;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l5;
            l20 = l2;
            l21 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l15)?;
            ops::i32_store8(vm, 0, l22, 4u32, l16)?;
            ops::i32_store(vm, 0, l22, 8u32, l18)?;
            ops::i32_store(vm, 0, l22, 12u32, l19)?;
            ops::i64_store(vm, 0, l22, 16u32, l20)?;
            ops::i32_store(vm, 0, l22, 24u32, l21)?;
            l23 = l22;
            return Ok(l23);
        }
    }
    l24 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l24, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l7 = s_i64_0;
    'blk_4: {
        if l8 != 0 {
            'blk_5: {
                if ops::i64_ge_u(l7, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l25 = 1114112i64;
                    l26 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_2;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l27, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l28 = l6;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    l32 = l5;
                    l33 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l34, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l34, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l34, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l35 = s_i32_1;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 7021147503595776358i64)?;
                    ops::i32_store8(vm, 0, l35, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l35, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l35, 26u32, 109i32)?;
                    ops::i32_store8(vm, 0, l35, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l35, 28u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l34, l35, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 7020021577745986149i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l36, 24u32, 7451613997850060654i64)?;
                    ops::i32_store8(vm, 0, l36, 32u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l36, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l29)?;
                    ops::i32_store(vm, 0, l38, 8u32, l31)?;
                    ops::i32_store(vm, 0, l38, 12u32, l32)?;
                    ops::i64_store(vm, 0, l38, 16u32, l33)?;
                    ops::i32_store(vm, 0, l38, 24u32, l37)?;
                    l39 = l38;
                    return Ok(l39);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    l40 = 0i32;
    'blk_7: {
        if ops::i64_lt_u(l7, l3) != 0 {
            l41 = 1114112i64;
            l42 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_2;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l43, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l40 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l7, 1i64), host)?;
            l7 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l6, l1, l7, l5, 0i32, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l45 = l6;
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            l49 = l5;
            l50 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l44, 24u32)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l45)?;
            ops::i32_store8(vm, 0, l52, 4u32, l46)?;
            ops::i32_store(vm, 0, l52, 8u32, l48)?;
            ops::i32_store(vm, 0, l52, 12u32, l49)?;
            ops::i64_store(vm, 0, l52, 16u32, l50)?;
            ops::i32_store(vm, 0, l52, 24u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l44, 16u32)?;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l7 = s_i64_0;
    'blk_10: {
        if l40 != 0 {
            'blk_11: {
                if ops::i64_ge_u(l7, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l54 = 1114112i64;
                    l55 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_2;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l7, l56, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l57 = l6;
                    l58 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    l61 = l5;
                    l62 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l63, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l63, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l63, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 8079568156980634995i64)?;
                    ops::i32_store8(vm, 0, l64, 24u32, 97i32)?;
                    ops::i32_store8(vm, 0, l64, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l64, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l64, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l64, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l63, l64, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 7791348753145947508i64)?;
                    ops::i64_store(vm, 0, l65, 24u32, 7598543857531711073i64)?;
                    ops::i32_store8(vm, 0, l65, 32u32, 103i32)?;
                    ops::i32_store8(vm, 0, l65, 33u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l65, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l57)?;
                    ops::i32_store8(vm, 0, l67, 4u32, l58)?;
                    ops::i32_store(vm, 0, l67, 8u32, l60)?;
                    ops::i32_store(vm, 0, l67, 12u32, l61)?;
                    ops::i64_store(vm, 0, l67, 16u32, l62)?;
                    ops::i32_store(vm, 0, l67, 24u32, l66)?;
                    l68 = l67;
                    return Ok(l68);
                } else {
                }
            }
            l7 = ops::i64_add(l7, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l69 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l69, l5, host)?;
    l70 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
    l71 = s_i32_1;
    s_i32_1 = ops::i32_load(vm, 0, l44, 8u32)?;
    l72 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l70)?;
    ops::i32_store(vm, 0, l73, 8u32, l71)?;
    ops::i32_store(vm, 0, l73, 12u32, l72)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l69, l73, host)?;
    l74 = l6;
    l75 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l69, host)?;
    l78 = s_i32_0;
    l79 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l74)?;
    ops::i32_store8(vm, 0, l82, 4u32, l75)?;
    ops::i32_store(vm, 0, l82, 8u32, l77)?;
    ops::i32_store(vm, 0, l82, 12u32, l78)?;
    ops::i64_store(vm, 0, l82, 16u32, l79)?;
    ops::i32_store(vm, 0, l82, 24u32, l81)?;
    l83 = l82;
    return Ok(l83);
    }

    #[inline(never)]
    pub fn f_f11f8b8d5508_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = ops::i64_add(l3, 1i64);
    'blk_1: {
        if ops::i64_ge_u(l6, l4) != 0 {
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l7 = s_i32_3;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 7453010347657421124i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 2334395545444115744i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7955925875246722932i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 8458727000962712608i64)?;
            ops::i32_store8(vm, 0, l7, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l7, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l7, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l7, 51u32, 116i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l3;
            let __t3 = s_i32_3;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l6, l10, host)?;
    l11 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 2239i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = ops::i64_add(l3, 2i64);
            'blk_4: {
                if ops::i64_ge_u(l12, l4) != 0 {
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l13 = s_i32_3;
                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                    ops::i32_store(vm, 0, l13, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l13, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l13, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l13, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l13, 32u32, 7152877783871678049i64)?;
                    ops::i64_store(vm, 0, l13, 40u32, 7955925646770844192i64)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l14 = s_i32_4;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l14, 16u32, 8458727000962712608i64)?;
                    ops::i32_store8(vm, 0, l14, 24u32, 109i32)?;
                    ops::i32_store8(vm, 0, l14, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l14, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l14, 27u32, 116i32)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, l14, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host)?;
                    let __t4 = l0;
                    let __t5 = l5;
                    let __t6 = l3;
                    let __t7 = s_i32_3;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
                } else {
                }
            }
            l15 = l0;
            l16 = 1i32;
            l17 = 1114112i64;
            l18 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_2;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l12, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 16u32, l20)?;
            l22 = l21;
            l23 = l5;
            l24 = ops::i64_add(l12, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l15)?;
            ops::i32_store8(vm, 0, l27, 4u32, l16)?;
            ops::i32_store(vm, 0, l27, 8u32, l22)?;
            ops::i32_store(vm, 0, l27, 12u32, l23)?;
            ops::i64_store(vm, 0, l27, 16u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l26)?;
            l28 = l27;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l28));
        } else {
        }
    }
    l29 = l0;
    vm.deduct_1(host)?;
    l30 = 1i32;
    l31 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l32, 16u32, l31)?;
    l33 = l32;
    l34 = l5;
    l35 = ops::i64_add(l6, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l29)?;
    ops::i32_store8(vm, 0, l38, 4u32, l30)?;
    ops::i32_store(vm, 0, l38, 8u32, l33)?;
    ops::i32_store(vm, 0, l38, 12u32, l34)?;
    ops::i64_store(vm, 0, l38, 16u32, l35)?;
    ops::i32_store(vm, 0, l38, 24u32, l37)?;
    l39 = l38;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l39));
    }

    #[inline(never)]
    pub fn f_f11f8b8d5508(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f11f8b8d5508_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_541606880b46(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l53: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 32i64), host)?;
    l2 = s_i32_0;
    l3 = 1116333i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l8, host)?;
    l9 = 1116315i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l11, host)?;
    l12 = 1114629i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l14, host)?;
    l15 = 1114428i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l17, host)?;
    l18 = 1116688i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l20, host)?;
    l21 = 2228427i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l23, host)?;
    l24 = 1114382i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l26, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l27, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l27, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l28 = 1114383i64;
    l29 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l30 = s_i32_1;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l30, host)?;
    l31 = 1116317i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l33, host)?;
    l34 = 1116688i64;
    l35 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l36 = s_i32_1;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l36, host)?;
    l37 = 2228427i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l39, host)?;
    l40 = 1114382i64;
    l41 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l42 = s_i32_1;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l42, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
    vm.deduct_1(host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    ops::i32_store(vm, 0, l43, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l43, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l44 = 1114383i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l46, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l47 = 1116316i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l49, host)?;
    l50 = 1116334i64;
    l51 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l52 = s_i32_1;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l52, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    l53 = s_i32_0;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_ec469ca82b95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l37: i32 = 0i32;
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
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = l3;
    l6 = 1116333i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l9 = l4;
            l10 = 1i32;
            l11 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l9)?;
            ops::i32_store8(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    l17 = 0i32;
    l18 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_4: {
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l22, s_i32_1, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l17 = 1i32;
                    } else {
                    }
                }
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if l17 != 0 {
            l23 = 1116333i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l4, l2, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l27 = l4;
                    l28 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    l32 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, l31)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    l34 = l33;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            'blk_8: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                    'blk_9: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                            l37 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l38 = l4;
                                    l39 = 0i32;
                                    l40 = l37;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, l38)?;
                                    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                    l42 = l41;
                                    l43 = l5;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                                    ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                    l45 = l44;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                            l5 = s_i32_0;
                        } else {
                        }
                    }
                    l46 = 1116333i64;
                    l47 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l48 = s_i32_3;
                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, l2, l48, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = l4;
                            l51 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l53, 4u32, l51)?;
                            ops::i32_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            l55 = l5;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, l54)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l56, 4u32, l55)?;
                            l57 = l56;
                            return Ok(l57);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                    l35 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            'blk_12: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l4, l1, l35, l5, host)?;
                    l58 = s_i32_0;
                    l59 = l58;
                    l60 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l59)?;
                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                    l62 = l61;
                    vm.deduct_1(host)?;
                    return Ok(l62);
                } else {
                }
            }
        } else {
        }
    }
    l63 = 1114112i64;
    l64 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l65 = s_i32_4;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_6;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 8usize, l4, l1, 0i64, 0i32, l65, 0i64, l66, host)?;
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l68 = l4;
            l69 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l67, 24u32)?;
            l70 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l68)?;
            ops::i32_store8(vm, 0, l71, 4u32, l69)?;
            ops::i32_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            l73 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l72)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            l75 = l74;
            return Ok(l75);
        } else {
        }
    }
    l76 = l4;
    l77 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l67, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l78 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l76)?;
    ops::i32_store8(vm, 0, l79, 4u32, l77)?;
    ops::i32_store(vm, 0, l79, 8u32, l78)?;
    l80 = l79;
    l81 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l80)?;
    ops::i32_store(vm, 0, l82, 4u32, l81)?;
    l83 = l82;
    return Ok(l83);
    }

}
