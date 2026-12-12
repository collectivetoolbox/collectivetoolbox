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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_12`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_df1a95fdc1f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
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
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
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
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l8, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l8, l9), host)?;
    l10 = s_i32_0;
    l11 = l0;
    l12 = 0i32;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    l17 = 0i32;
    l18 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l19 = s_i32_0;
    l20 = 0i32;
    l21 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l21, l8)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l21, s_i32_2, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l22, host)?;
            l23 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l23, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l23, 2239i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    l24 = ops::i64_add(l21, 1i64);
                    'blk_7: {
                        if ops::i64_lt_u(l24, l8) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l24, s_i32_2, host)?;
                            l25 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l25, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l25, host)?;
                            l19 = s_i32_0;
                            l20 = 1i32;
                            l21 = ops::i64_add(l24, 1i64);
                        } else {
                            l19 = l23;
                            l20 = 1i32;
                            l21 = l24;
                        }
                    }
                    'blk_8: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_9: {
                if l12 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_10: {
                        if l14 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l17;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    'blk_12: {
                        if l12 != 0 {
                            s_i32_0 = l13;
                        } else {
                            'blk_13: {
                                if l14 != 0 {
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
                                }
                            }
                        }
                    }
                    l26 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l23, l26) != 0 {
                            l12 = 0i32;
                            l14 = 0i32;
                            l15 = 0i32;
                            l16 = 0i32;
                            l17 = 0i32;
                            l18 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                            l19 = l23;
                            l20 = 1i32;
                            l21 = ops::i64_add(l21, 1i64);
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_15: {
                        if l12 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_16: {
                                if l14 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eqz(l18);
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_18: {
                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            'blk_20: {
                                                if ops::i32_eqz(l17) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_21: {
                                                        if ops::i32_eqz(l20) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_22: {
                                                                if ops::i32_ne(l19, 616i32) != 0 {
                                                                    s_i32_0 = ops::i32_ne(l19, 640i32);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        }
                                                    }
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
                    l27 = s_i32_0;
                    'blk_23: {
                        if l27 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l22, host)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l28, host)?;
                            'blk_24: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l28, host)?;
                                    l29 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                                    l11 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            l30 = l29;
                                            return Ok(l30);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                                            l31 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                                            l32 = ops::i64_extend_i32_u(s_i32_0);
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l31, 0i64, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l33 = s_i32_0;
                                            'blk_27: {
                                                if ops::i32_ge_u(l33, 584i32) != 0 {
                                                    s_i32_0 = ops::i32_le_u(l33, 593i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_29: {
                                                        if ops::i32_eq(l33, 610i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_30: {
                                                                if ops::i32_eq(l33, 627i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_31: {
                                                                        if ops::i32_eq(l33, 638i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_32: {
                                                                                if ops::i32_eq(l33, 645i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_eq(l33, 646i32);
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
                                            l34 = s_i32_0;
                                            'blk_33: {
                                                if ops::i32_eq(l33, 2192i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_34: {
                                                        if ops::i32_eq(l33, 2221i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_35: {
                                                                if ops::i32_eq(l33, 2203i32) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_36: {
                                                                        if ops::i32_eq(l33, 2217i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_37: {
                                                                                if ops::i32_eq(l33, 2223i32) != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    'blk_38: {
                                                                                        if ops::i32_eq(l33, 2224i32) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            'blk_39: {
                                                                                                if ops::i32_eq(l33, 2230i32) != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    'blk_40: {
                                                                                                        if ops::i32_eq(l33, 2199i32) != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            s_i32_0 = ops::i32_eq(l33, 2200i32);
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
                                            l35 = s_i32_0;
                                            'blk_41: {
                                                if ops::i64_gt_u(l32, 0i64) != 0 {
                                                    'blk_42: {
                                                        if ops::i32_eqz(l34) != 0 {
                                                            'blk_43: {
                                                                if ops::i32_eqz(l35) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l31, host)?;
                                                                    'blk_44: {
                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l31, host)?;
                                                                            'blk_45: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l31, host)?;
                                                                                    'blk_46: {
                                                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l31, host)?;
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
                                            l36 = s_i32_0;
                                            vm.deduct_1(host)?;
                                            'blk_47: {
                                                if l36 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l2, l28, host)?;
                                                    l37 = s_i32_0;
                                                    l38 = l31;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l31, host)?;
                                                    'blk_48: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l32, host)?;
                                                            l39 = s_i32_0;
                                                            l40 = 0i64;
                                                            'blk_49: {
                                                                'blk_50: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l40, l32)) != 0 {
                                                                        break 'blk_49;
                                                                    }
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l31, l40, s_i32_2, host)?;
                                                                    l41 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l41, host)?;
                                                                    l42 = s_i32_0;
                                                                    'blk_51: {
                                                                        if ops::i32_eq(l42, 255i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = ops::i32_eq(l42, 2239i32);
                                                                        }
                                                                    }
                                                                    'blk_52: {
                                                                        if s_i32_0 != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l39, l41, host)?;
                                                                            l43 = ops::i64_add(l40, 1i64);
                                                                            'blk_53: {
                                                                                if ops::i64_lt_u(l43, l32) != 0 {
                                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l31, l43, s_i32_3, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l39, s_i32_1, host)?;
                                                                                    l40 = ops::i64_add(l43, 1i64);
                                                                                } else {
                                                                                    l40 = l43;
                                                                                }
                                                                            }
                                                                            continue 'blk_50;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                    'blk_54: {
                                                                        if ops::i32_eq(l42, s_i32_1) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l41, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_55: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l41, host)?;
                                                                            l44 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l37, l44, host)?;
                                                                            'blk_56: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    l45 = 1114372i64;
                                                                                    l46 = 0i64;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                    l47 = s_i32_1;
                                                                                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                                                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                                                                    l48 = l47;
                                                                                    l49 = l41;
                                                                                    l50 = 1114373i64;
                                                                                    l51 = 0i64;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                    l52 = s_i32_1;
                                                                                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                                                                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                                                                    l53 = l52;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                                                                                    l54 = s_i32_1;
                                                                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l54, 4u32, 3i32)?;
                                                                                    ops::i32_store(vm, 0, l54, 8u32, 3i32)?;
                                                                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                                                                    ops::i32_store(vm, 0, l54, 16u32, l48)?;
                                                                                    ops::i32_store(vm, 0, l54, 20u32, l49)?;
                                                                                    ops::i32_store(vm, 0, l54, 24u32, l53)?;
                                                                                    vm.enter_call()?;
                                                                                    let __call_res = Self::f_df1a95fdc1f8(vm, dispatch, g_map, c_map, l11, l54, l37, host);
                                                                                    vm.exit_call();
                                                                                    s_i32_0 = __call_res?;
                                                                                    l55 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
                                                                                    l11 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                                                    'blk_57: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l56 = l55;
                                                                                            return Ok(l56);
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 4u32)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                                                    'blk_58: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, s_i32_0, 0i64, host)?;
                                                                                            l57 = s_i32_0;
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
                                                                                            'blk_59: {
                                                                                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                                                                                                    l58 = s_i32_0;
                                                                                                    s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l39, s_i32_1, host)?;
                                                                                                    l40 = ops::i64_add(l40, 1i64);
                                                                                                    continue 'blk_50;
                                                                                                } else {
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                                                                                                    l59 = s_i32_0;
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
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l39, l41, host)?;
                                                                    l40 = ops::i64_add(l40, 1i64);
                                                                    continue 'blk_50;
                                                                    break 'blk_50;
                                                                }
                                                            }
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l39, host)?;
                                                            l38 = s_i32_0;
                                                        } else {
                                                        }
                                                    }
                                                    'blk_60: {
                                                        if l14 != 0 {
                                                            'blk_61: {
                                                                if ops::i32_eqz(l15) != 0 {
                                                                    s_i32_0 = ops::i32_eqz(l16);
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    l60 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                                                    l61 = ops::i64_extend_i32_u(s_i32_0);
                                                    l62 = 0i64;
                                                    'blk_62: {
                                                        'blk_63: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l62, l61)) != 0 {
                                                                break 'blk_62;
                                                            }
                                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, l62, s_i32_2, host)?;
                                                            l63 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l63, host)?;
                                                            l64 = s_i32_0;
                                                            'blk_64: {
                                                                if ops::i32_eq(l64, 2239i32) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l63, host)?;
                                                                    l65 = ops::i64_add(l62, 1i64);
                                                                    'blk_65: {
                                                                        if ops::i64_lt_u(l65, l61) != 0 {
                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, l65, s_i32_2, host)?;
                                                                            l66 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l66, host)?;
                                                                            'blk_66: {
                                                                                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                                                                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l62, 2i64), l61);
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            'blk_67: {
                                                                                if s_i32_0 != 0 {
                                                                                    l67 = 1114367i64;
                                                                                    l68 = 0i64;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                    l69 = s_i32_1;
                                                                                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                                                                                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l69, host)?;
                                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, ops::i64_add(l62, 2i64), s_i32_3, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                                                                                    l62 = ops::i64_add(l62, 3i64);
                                                                                    continue 'blk_63;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l66, host)?;
                                                                            'blk_68: {
                                                                                if ops::i32_eq(s_i32_0, l26) != 0 {
                                                                                    l70 = 1114367i64;
                                                                                    l71 = 0i64;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                                    l72 = s_i32_1;
                                                                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                                                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l72, host)?;
                                                                                } else {
                                                                                }
                                                                            }
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l66, host)?;
                                                                            l62 = ops::i64_add(l65, 1i64);
                                                                        } else {
                                                                            l62 = l65;
                                                                        }
                                                                    }
                                                                    continue 'blk_63;
                                                                } else {
                                                                }
                                                            }
                                                            'blk_69: {
                                                                if ops::i32_eq(l64, 255i32) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l63, host)?;
                                                                    l73 = ops::i64_add(l62, 1i64);
                                                                    'blk_70: {
                                                                        if ops::i64_lt_u(l73, l61) != 0 {
                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l38, l73, s_i32_3, host)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                                                                            l62 = ops::i64_add(l73, 1i64);
                                                                        } else {
                                                                            l62 = l73;
                                                                        }
                                                                    }
                                                                    continue 'blk_63;
                                                                } else {
                                                                }
                                                            }
                                                            'blk_71: {
                                                                if ops::i32_eq(l64, l26) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_72: {
                                                                        if l60 != 0 {
                                                                            'blk_73: {
                                                                                if ops::i64_eq(l62, 0i64) != 0 {
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l63, host)?;
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                    'blk_74: {
                                                                                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = ops::i32_eq(l64, 262i32);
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
                                                            l74 = s_i32_0;
                                                            'blk_75: {
                                                                if l74 != 0 {
                                                                    l75 = 1114367i64;
                                                                    l76 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l77 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l77, 0u32, l75)?;
                                                                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l77, host)?;
                                                                } else {
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l63, host)?;
                                                            l62 = ops::i64_add(l62, 1i64);
                                                            continue 'blk_63;
                                                            break 'blk_63;
                                                        }
                                                    }
                                                    'blk_76: {
                                                        if l14 != 0 {
                                                            l16 = 1i32;
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l19 = s_i32_0;
                                                    l20 = 1i32;
                                                    l21 = ops::i64_add(l21, 1i64);
                                                    continue 'blk_4;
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
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                    'blk_77: {
                        if l14 != 0 {
                            l16 = 1i32;
                        } else {
                        }
                    }
                    l19 = l23;
                    l20 = 1i32;
                    l21 = ops::i64_add(l21, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_78: {
                if ops::i32_eq(l23, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l23, 247i32);
                }
            }
            'blk_79: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                } else {
                    'blk_80: {
                        if ops::i32_eq(l23, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l23, 250i32);
                        }
                    }
                    'blk_81: {
                        if s_i32_0 != 0 {
                            l12 = 1i32;
                            l13 = 251i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                        } else {
                            'blk_82: {
                                if ops::i32_eq(l23, 270i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                                    l14 = 1i32;
                                    l15 = 0i32;
                                    l16 = 0i32;
                                    l78 = l8;
                                    l79 = ops::i64_add(l21, 1i64);
                                    'blk_83: {
                                        'blk_84: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l79, l8)) != 0 {
                                                break 'blk_83;
                                            }
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l79, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l80 = s_i32_0;
                                            'blk_85: {
                                                if ops::i32_eq(l80, 255i32) != 0 {
                                                    l79 = ops::i64_add(l79, 2i64);
                                                } else {
                                                    'blk_86: {
                                                        if ops::i32_eq(l80, 271i32) != 0 {
                                                            l78 = l79;
                                                            break 'blk_83;
                                                        } else {
                                                            l79 = ops::i64_add(l79, 1i64);
                                                        }
                                                    }
                                                }
                                            }
                                            continue 'blk_84;
                                            break 'blk_84;
                                        }
                                    }
                                    'blk_87: {
                                        if ops::i64_lt_u(l78, l8) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 1i64), s_i32_2, host)?;
                                            l81 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l81, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            'blk_88: {
                                                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                                                    s_i32_0 = ops::i64_lt_u(ops::i64_add(l21, 2i64), l78);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_89: {
                                                if s_i32_0 != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l81, host)?;
                                                    l15 = 1i32;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l19 = s_i32_0;
                                                    l20 = 1i32;
                                                    l21 = ops::i64_add(l21, 2i64);
                                                    continue 'blk_4;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l81, host)?;
                                                    'blk_90: {
                                                        if ops::i32_eq(s_i32_0, 262i32) != 0 {
                                                            l82 = 1i64;
                                                            l83 = ops::i64_add(l21, 2i64);
                                                            l84 = l8;
                                                            'blk_91: {
                                                                'blk_92: loop {
                                                                    vm.deduct_1(host)?;
                                                                    'blk_93: {
                                                                        if ops::i64_lt_u(l83, l78) != 0 {
                                                                            s_i32_0 = ops::i64_gt_u(l82, 0i64);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                                        break 'blk_91;
                                                                    }
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l83, s_i32_2, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                                    l85 = s_i32_0;
                                                                    'blk_94: {
                                                                        if ops::i32_eq(l85, 255i32) != 0 {
                                                                            l83 = ops::i64_add(l83, 2i64);
                                                                        } else {
                                                                            'blk_95: {
                                                                                if ops::i32_eq(l85, 262i32) != 0 {
                                                                                    l82 = ops::i64_add(l82, 1i64);
                                                                                } else {
                                                                                    'blk_96: {
                                                                                        if ops::i32_eq(l85, 263i32) != 0 {
                                                                                            l82 = ops::i64_sub(l82, 1i64);
                                                                                            'blk_97: {
                                                                                                if ops::i64_eq(l82, 0i64) != 0 {
                                                                                                    l84 = l83;
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            l83 = ops::i64_add(l83, 1i64);
                                                                        }
                                                                    }
                                                                    continue 'blk_92;
                                                                    break 'blk_92;
                                                                }
                                                            }
                                                            'blk_98: {
                                                                if ops::i64_lt_u(ops::i64_add(l84, 1i64), l78) != 0 {
                                                                    l86 = ops::i64_add(l21, 1i64);
                                                                    'blk_99: {
                                                                        'blk_100: loop {
                                                                            vm.deduct_1(host)?;
                                                                            if ops::i32_eqz(ops::i64_le_u(l86, l84)) != 0 {
                                                                                break 'blk_99;
                                                                            }
                                                                            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l86, s_i32_3, host)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                                                                            l86 = ops::i64_add(l86, 1i64);
                                                                            continue 'blk_100;
                                                                            break 'blk_100;
                                                                        }
                                                                    }
                                                                    l15 = 1i32;
                                                                    l19 = 263i32;
                                                                    vm.deduct_1(host)?;
                                                                    l20 = 1i32;
                                                                    l21 = ops::i64_add(l84, 1i64);
                                                                    continue 'blk_4;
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
                                } else {
                                    'blk_101: {
                                        if ops::i32_eq(l23, 260i32) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 1i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l87 = s_i32_0;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 2i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l88 = s_i32_0;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l21, 3i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l89 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                                            'blk_102: {
                                                if ops::i32_eq(l87, 262i32) != 0 {
                                                    s_i32_0 = ops::i32_eq(l88, 280i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_103: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l17 = 1i32;
                                                    'blk_104: {
                                                        if ops::i32_eq(l87, 640i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            'blk_105: {
                                                                if ops::i32_eq(l87, 262i32) != 0 {
                                                                    'blk_106: {
                                                                        if ops::i32_eq(l88, 640i32) != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            'blk_107: {
                                                                                if ops::i32_eq(l88, 310i32) != 0 {
                                                                                    s_i32_0 = ops::i32_eq(l89, 640i32);
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    l18 = s_i32_0;
                                                    'blk_108: {
                                                        if ops::i32_eqz(l18) != 0 {
                                                            vm.deduct_1(host)?;
                                                            s_i32_0 = ops::i32_eq(l87, 262i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_109: {
                                                        if s_i32_0 != 0 {
                                                            vm.deduct_1(host)?;
                                                            l90 = l8;
                                                            l91 = ops::i64_add(l21, 1i64);
                                                            'blk_110: {
                                                                'blk_111: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l91, l8)) != 0 {
                                                                        break 'blk_110;
                                                                    }
                                                                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l91, s_i32_2, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                                    l92 = s_i32_0;
                                                                    'blk_112: {
                                                                        if ops::i32_eq(l92, 255i32) != 0 {
                                                                            l91 = ops::i64_add(l91, 2i64);
                                                                        } else {
                                                                            'blk_113: {
                                                                                if ops::i32_eq(l92, 261i32) != 0 {
                                                                                    l90 = l91;
                                                                                    break 'blk_110;
                                                                                } else {
                                                                                    l91 = ops::i64_add(l91, 1i64);
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    continue 'blk_111;
                                                                    break 'blk_111;
                                                                }
                                                            }
                                                            'blk_114: {
                                                                if ops::i64_lt_u(l90, l8) != 0 {
                                                                    l93 = 1i64;
                                                                    l94 = ops::i64_add(l21, 2i64);
                                                                    l95 = l8;
                                                                    'blk_115: {
                                                                        'blk_116: loop {
                                                                            vm.deduct_1(host)?;
                                                                            'blk_117: {
                                                                                if ops::i64_lt_u(l94, l90) != 0 {
                                                                                    s_i32_0 = ops::i64_gt_u(l93, 0i64);
                                                                                } else {
                                                                                    s_i32_0 = 0i32;
                                                                                }
                                                                            }
                                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                                break 'blk_115;
                                                                            }
                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l94, s_i32_2, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                                                            l96 = s_i32_0;
                                                                            'blk_118: {
                                                                                if ops::i32_eq(l96, 255i32) != 0 {
                                                                                    l94 = ops::i64_add(l94, 2i64);
                                                                                } else {
                                                                                    'blk_119: {
                                                                                        if ops::i32_eq(l96, 262i32) != 0 {
                                                                                            l93 = ops::i64_add(l93, 1i64);
                                                                                        } else {
                                                                                            'blk_120: {
                                                                                                if ops::i32_eq(l96, 263i32) != 0 {
                                                                                                    l93 = ops::i64_sub(l93, 1i64);
                                                                                                    'blk_121: {
                                                                                                        if ops::i64_eq(l93, 0i64) != 0 {
                                                                                                            l95 = l94;
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                } else {
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    l94 = ops::i64_add(l94, 1i64);
                                                                                }
                                                                            }
                                                                            continue 'blk_116;
                                                                            break 'blk_116;
                                                                        }
                                                                    }
                                                                    'blk_122: {
                                                                        if ops::i64_lt_u(l95, l90) != 0 {
                                                                            l97 = ops::i64_add(l21, 1i64);
                                                                            'blk_123: {
                                                                                'blk_124: loop {
                                                                                    vm.deduct_1(host)?;
                                                                                    if ops::i32_eqz(ops::i64_le_u(l97, l95)) != 0 {
                                                                                        break 'blk_123;
                                                                                    }
                                                                                    s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l97, s_i32_3, host)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                                                                                    l97 = ops::i64_add(l97, 1i64);
                                                                                    continue 'blk_124;
                                                                                    break 'blk_124;
                                                                                }
                                                                            }
                                                                            l19 = 263i32;
                                                                            l20 = 1i32;
                                                                            l21 = ops::i64_add(l95, 1i64);
                                                                            continue 'blk_4;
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
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            'blk_125: {
                                                if ops::i32_eq(l23, s_i32_1) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l22, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_126: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l22, host)?;
                                                    l98 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l98, host)?;
                                                    'blk_127: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            'blk_128: {
                                                                if ops::i32_eqz(l20) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_129: {
                                                                        if ops::i32_ne(l19, 616i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l19, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    l99 = s_i32_0;
                                                    'blk_130: {
                                                        if l99 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l98, host)?;
                                                            l100 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
                                                            l11 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                            'blk_131: {
                                                                if s_i32_0 != 0 {
                                                                    l101 = l100;
                                                                    return Ok(l101);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                            'blk_132: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
                                                                    l102 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l102, host)?;
                                                                    'blk_133: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l102, host)?;
                                                                            'blk_134: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l102, host)?;
                                                                                    'blk_135: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l102, host)?;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    vm.deduct_1(host)?;
                                                                    'blk_136: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l2, l98, host)?;
                                                                            vm.enter_call()?;
                                                                            let __call_res = Self::f_df1a95fdc1f8(vm, dispatch, g_map, c_map, l11, l102, s_i32_2, host);
                                                                            vm.exit_call();
                                                                            s_i32_0 = __call_res?;
                                                                            l103 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
                                                                            l11 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l103, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                                            'blk_137: {
                                                                                if s_i32_0 != 0 {
                                                                                    l104 = l103;
                                                                                    return Ok(l104);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_1 = ops::i32_load(vm, 0, l103, 8u32)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l10, s_i32_1, host)?;
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                            l19 = s_i32_0;
                                                                            l20 = 1i32;
                                                                            l21 = ops::i64_add(l21, 1i64);
                                                                            continue 'blk_4;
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
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l22, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            vm.deduct_1(host)?;
            l19 = l23;
            l20 = 1i32;
            l21 = ops::i64_add(l21, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l105 = l11;
    l106 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l10, host)?;
    l107 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l108 = s_i32_0;
    ops::i32_store(vm, 0, l108, 0u32, l105)?;
    ops::i32_store8(vm, 0, l108, 4u32, l106)?;
    ops::i32_store(vm, 0, l108, 8u32, l107)?;
    l109 = l108;
    return Ok(l109);
    }

    #[inline(never)]
    pub fn f_6ca61b68a7d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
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
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
            l11 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l11, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l11, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l12 = ops::i64_add(l9, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l12, l8) != 0 {
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l12, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l12, 1i64);
                        } else {
                            l9 = l12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l11, 203i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_7;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l13 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l13, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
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
                if ops::i32_eq(l11, 6i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_11;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l14 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l14, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
                            'blk_13: {
                                if ops::i32_eq(s_i32_0, 7i32) != 0 {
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
                if ops::i32_eq(l11, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_15;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
                            l16 = s_i32_0;
                            'blk_17: {
                                if ops::i32_eq(l16, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l16, 2239i32);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                                    l17 = ops::i64_add(l9, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l17, l8) != 0 {
                                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l17, s_i32_3, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l17, 1i64);
                                        } else {
                                            l9 = l17;
                                        }
                                    }
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            'blk_20: {
                                if ops::i32_eq(l16, 271i32) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_21: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l18, host)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l19 = l5;
                                    l20 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 52i32, host)?;
                                    l21 = s_i32_0;
                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                    ops::i32_store(vm, 0, l21, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l21, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l21, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l21, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l21, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l21, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l21, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l21, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l21, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l21, 51u32, 100i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l21, host)?;
                                    l22 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, l19)?;
                                    ops::i32_store8(vm, 0, l23, 4u32, l20)?;
                                    ops::i32_store(vm, 0, l23, 8u32, l22)?;
                                    l24 = l23;
                                    return Ok(l24);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l26 = l5;
                                    l27 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l26)?;
                                    ops::i32_store8(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l18, host)?;
                                    l31 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                                    l32 = s_i32_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_6ca61b68a7d7(vm, dispatch, g_map, c_map, l5, l32, l6, l3, l31, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l33 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                    'blk_26: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l34 = l33;
                                            return Ok(l34);
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l33, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    'blk_27: {
                        if ops::i32_eq(l11, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l11, 260i32);
                        }
                    }
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_29: {
                                if ops::i32_eq(l11, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l11, 261i32);
                                }
                            }
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    'blk_31: {
                                        if ops::i64_gt_u(l6, 0i64) != 0 {
                                            l6 = ops::i64_sub(l6, 1i64);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                    }
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l10, host)?;
            l35 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_32: {
                if ops::i32_ne(l35, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l35, host)?;
                    'blk_33: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l36, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    l37 = l5;
                                    l38 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 52i32, host)?;
                                    l39 = s_i32_0;
                                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                                    ops::i32_store(vm, 0, l39, 4u32, 36i32)?;
                                    ops::i32_store(vm, 0, l39, 8u32, 36i32)?;
                                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l39, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l39, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l39, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l39, 40u32, 8390891550143434067i64)?;
                                    ops::i32_store8(vm, 0, l39, 48u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l39, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l39, 50u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l39, 51u32, 100i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l39, host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, l37)?;
                                    ops::i32_store8(vm, 0, l41, 4u32, l38)?;
                                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                    l42 = l41;
                                    return Ok(l42);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    l44 = l5;
                                    l45 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                    l46 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l47 = s_i32_0;
                                    ops::i32_store(vm, 0, l47, 0u32, l44)?;
                                    ops::i32_store8(vm, 0, l47, 4u32, l45)?;
                                    ops::i32_store(vm, 0, l47, 8u32, l46)?;
                                    l48 = l47;
                                    return Ok(l48);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l36, host)?;
                                    l49 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                                    l50 = s_i32_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_6ca61b68a7d7(vm, dispatch, g_map, c_map, l5, l50, l6, l3, l49, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l51 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                    'blk_37: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l52 = l51;
                                            return Ok(l52);
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l51, 8u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                                    l9 = ops::i64_add(l9, 1i64);
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
            l53 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l53, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l53, host)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            l54 = l5;
                            l55 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 47i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 31i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 31i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l56, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l56, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l56, 32u32, 4708267568373264999i64)?;
                            ops::i32_store8(vm, 0, l56, 40u32, 83i32)?;
                            ops::i32_store8(vm, 0, l56, 41u32, 77i32)?;
                            ops::i32_store8(vm, 0, l56, 42u32, 32i32)?;
                            ops::i32_store8(vm, 0, l56, 43u32, 110i32)?;
                            ops::i32_store8(vm, 0, l56, 44u32, 111i32)?;
                            ops::i32_store8(vm, 0, l56, 45u32, 100i32)?;
                            ops::i32_store8(vm, 0, l56, 46u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l56, host)?;
                            l57 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l54)?;
                            ops::i32_store8(vm, 0, l58, 4u32, l55)?;
                            ops::i32_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l5, l53, host)?;
                    l60 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l61 = l5;
                            l62 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                            l63 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, l61)?;
                            ops::i32_store8(vm, 0, l64, 4u32, l62)?;
                            ops::i32_store(vm, 0, l64, 8u32, l63)?;
                            l65 = l64;
                            return Ok(l65);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 1i32, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l66 = l5;
                            l67 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 54i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 38i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 38i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 4708267568373264967i64)?;
                            ops::i64_store(vm, 0, l68, 24u32, 2334382411613228371i64)?;
                            ops::i64_store(vm, 0, l68, 32u32, 7598543892943762281i64)?;
                            ops::i64_store(vm, 0, l68, 40u32, 7955925892589447022i64)?;
                            ops::i32_store8(vm, 0, l68, 48u32, 97i32)?;
                            ops::i32_store8(vm, 0, l68, 49u32, 99i32)?;
                            ops::i32_store8(vm, 0, l68, 50u32, 116i32)?;
                            ops::i32_store8(vm, 0, l68, 51u32, 105i32)?;
                            ops::i32_store8(vm, 0, l68, 52u32, 118i32)?;
                            ops::i32_store8(vm, 0, l68, 53u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l68, host)?;
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l66)?;
                            ops::i32_store8(vm, 0, l70, 4u32, l67)?;
                            ops::i32_store(vm, 0, l70, 8u32, l69)?;
                            l71 = l70;
                            return Ok(l71);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l60, 8u32)?;
                    l72 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    'blk_42: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l72, 0i64, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_43: {
                                if ops::i32_eq(s_i32_0, 586i32) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l72, 1i64, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 615i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l73 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l74 = l75;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l3, l53, host)?;
                    l76 = s_i32_0;
                    l77 = l4;
                    'blk_44: {
                        if l73 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l53, host)?;
                            'blk_45: {
                                if s_i32_0 != 0 {
                                    l78 = l5;
                                    l79 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 59i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l80, 4u32, 43i32)?;
                                    ops::i32_store(vm, 0, l80, 8u32, 43i32)?;
                                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l80, 16u32, 8675375877181372739i64)?;
                                    ops::i64_store(vm, 0, l80, 24u32, 2334956330750468464i64)?;
                                    ops::i64_store(vm, 0, l80, 32u32, 4708267568373264999i64)?;
                                    ops::i64_store(vm, 0, l80, 40u32, 8388363798446099795i64)?;
                                    ops::i64_store(vm, 0, l80, 48u32, 7526766700062253177i64)?;
                                    ops::i32_store8(vm, 0, l80, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l80, 57u32, 110i32)?;
                                    ops::i32_store8(vm, 0, l80, 58u32, 100i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l80, host)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l78)?;
                                    ops::i32_store8(vm, 0, l82, 4u32, l79)?;
                                    ops::i32_store(vm, 0, l82, 8u32, l81)?;
                                    l83 = l82;
                                    return Ok(l83);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l53, host)?;
                            l77 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l10, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                            l5 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    l85 = l5;
                                    l86 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, l85)?;
                                    ops::i32_store8(vm, 0, l88, 4u32, l86)?;
                                    ops::i32_store(vm, 0, l88, 8u32, l87)?;
                                    l89 = l88;
                                    return Ok(l89);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 1i32, host)?;
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    l90 = l5;
                                    l91 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 61i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                    ops::i32_store(vm, 0, l92, 4u32, 45i32)?;
                                    ops::i32_store(vm, 0, l92, 8u32, 45i32)?;
                                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l92, 16u32, 7954799949753971271i64)?;
                                    ops::i64_store(vm, 0, l92, 24u32, 8314040875788560756i64)?;
                                    ops::i64_store(vm, 0, l92, 32u32, 7598807740088020512i64)?;
                                    ops::i64_store(vm, 0, l92, 40u32, 2327608122520135030i64)?;
                                    ops::i64_store(vm, 0, l92, 48u32, 8317990652099126628i64)?;
                                    ops::i32_store8(vm, 0, l92, 56u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l92, 57u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l92, 58u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l92, 59u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l92, 60u32, 110i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l92, host)?;
                                    l93 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store(vm, 0, l94, 0u32, l90)?;
                                    ops::i32_store8(vm, 0, l94, 4u32, l91)?;
                                    ops::i32_store(vm, 0, l94, 8u32, l93)?;
                                    l95 = l94;
                                    return Ok(l95);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                            l74 = s_i32_0;
                        } else {
                            l96 = l53;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                            l97 = s_i32_2;
                            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                            ops::i32_store(vm, 0, l97, 4u32, 1i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l97, 16u32, l96)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l5, l72, l97, host)?;
                            l98 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_48: {
                                if s_i32_0 != 0 {
                                    l99 = l5;
                                    l100 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, l99)?;
                                    ops::i32_store8(vm, 0, l102, 4u32, l100)?;
                                    ops::i32_store(vm, 0, l102, 8u32, l101)?;
                                    l103 = l102;
                                    return Ok(l103);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l98, 8u32)?;
                            l74 = s_i32_0;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l74, l6, host)?;
                    l104 = s_i32_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_6ca61b68a7d7(vm, dispatch, g_map, c_map, l5, l104, l6, l76, l77, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                    'blk_49: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l106 = l105;
                            return Ok(l106);
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l105, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l53, s_i32_1, host)?;
            'blk_50: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l53, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_51: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l53, host)?;
                    'blk_52: {
                        if s_i32_0 != 0 {
                            l107 = l5;
                            l108 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 52i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l109, 16u32, 8675375877181372739i64)?;
                            ops::i64_store(vm, 0, l109, 24u32, 2334956330750468464i64)?;
                            ops::i64_store(vm, 0, l109, 32u32, 4708267568373264999i64)?;
                            ops::i64_store(vm, 0, l109, 40u32, 8390891550143434067i64)?;
                            ops::i32_store8(vm, 0, l109, 48u32, 104i32)?;
                            ops::i32_store8(vm, 0, l109, 49u32, 97i32)?;
                            ops::i32_store8(vm, 0, l109, 50u32, 110i32)?;
                            ops::i32_store8(vm, 0, l109, 51u32, 100i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l109, host)?;
                            l110 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, l107)?;
                            ops::i32_store8(vm, 0, l111, 4u32, l108)?;
                            ops::i32_store(vm, 0, l111, 8u32, l110)?;
                            l112 = l111;
                            return Ok(l112);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l5, l10, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l113 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                    'blk_53: {
                        if s_i32_0 != 0 {
                            l114 = l5;
                            l115 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                            l116 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, l114)?;
                            ops::i32_store8(vm, 0, l117, 4u32, l115)?;
                            ops::i32_store(vm, 0, l117, 8u32, l116)?;
                            l118 = l117;
                            return Ok(l118);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l53, host)?;
                            vm.deduct_1(host)?;
                            l119 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                            l120 = s_i32_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_6ca61b68a7d7(vm, dispatch, g_map, c_map, l5, l120, l6, l3, l119, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l121 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 4u32)?;
                            'blk_55: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l122 = l121;
                                    return Ok(l122);
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l121, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
            vm.deduct_1(host)?;
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l123 = l5;
    l124 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l7, host)?;
    l125 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, l123)?;
    ops::i32_store8(vm, 0, l126, 4u32, l124)?;
    ops::i32_store(vm, 0, l126, 8u32, l125)?;
    l127 = l126;
    return Ok(l127);
    }

    #[inline(never)]
    pub fn f_f5e03bc478c6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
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
    let mut l113: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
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
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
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
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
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
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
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
    let mut l349: i64 = 0i64;
    let mut l350: i64 = 0i64;
    let mut l351: i64 = 0i64;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
    let mut l357: i64 = 0i64;
    let mut l358: i32 = 0i32;
    let mut l359: i64 = 0i64;
    let mut l360: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l3 = s_i32_2;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l1, l2, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, l5)?;
                    ops::i32_store(vm, 0, l9, 4u32, l7)?;
                    ops::i32_store(vm, 0, l9, 8u32, l8)?;
                    l10 = l9;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l2 = s_i32_0;
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l2, 0i64, host)?;
    l11 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 54i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l12, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l12, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l12, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l12, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l12, 53u32, 110i32)?;
            let __t0 = l12;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l2, l11, l15, host)?;
    l16 = s_i32_0;
    l17 = 1116720i64;
    l18 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_2;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l16, l19, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 4u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l21)?;
            ops::i32_store(vm, 0, l25, 4u32, l23)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 5u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l27, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l27, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l27, 40u32, 2338621054691339372i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l27, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l27, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l27, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l27, 65u32, 56i32)?;
            let __t1 = l27;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t1);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l2, ops::i64_add(l11, 1i64), host)?;
    l11 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_6: {
        if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l28, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l28, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l28, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l28, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l28, 65u32, 116i32)?;
            let __t2 = l28;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t2);
        } else {
        }
    }
    l29 = 0i32;
    l30 = 1114112i64;
    l31 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_2;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l2, l11, l32, host)?;
    l33 = 1114370i64;
    l34 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l35 = s_i32_1;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l35, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l29 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l2, ops::i64_add(l11, 1i64), host)?;
            l11 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l2, l11, host)?;
    l36 = s_i32_0;
    l38 = l36;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    'blk_8: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l39 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l2, s_i64_1, host)?;
            l11 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l40 = s_i32_0;
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            l44 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l41)?;
            ops::i32_store(vm, 0, l45, 4u32, l43)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
        }
    }
    l37 = s_i32_0;
    'blk_9: {
        if l29 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_10: {
                if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l47 = 1114112i64;
                    l48 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l49 = s_i32_2;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l2, l11, l49, host)?;
                    l50 = 1114371i64;
                    l51 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_1;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l52, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 84i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 68i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 68i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l53, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l53, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l53, 32u32, 2321945572294214702i64)?;
                    ops::i64_store(vm, 0, l53, 40u32, 7310579615589884272i64)?;
                    ops::i64_store(vm, 0, l53, 48u32, 7593478464387358834i64)?;
                    ops::i64_store(vm, 0, l53, 56u32, 4836987397590902126i64)?;
                    ops::i64_store(vm, 0, l53, 64u32, 7152970142848544367i64)?;
                    ops::i64_store(vm, 0, l53, 72u32, 8022150560166868051i64)?;
                    ops::i32_store8(vm, 0, l53, 80u32, 87i32)?;
                    ops::i32_store8(vm, 0, l53, 81u32, 97i32)?;
                    ops::i32_store8(vm, 0, l53, 82u32, 115i32)?;
                    ops::i32_store8(vm, 0, l53, 83u32, 109i32)?;
                    let __t3 = l53;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t3);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l2, ops::i64_add(l11, 1i64), host)?;
            l11 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_12: {
        if ops::i64_ne(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 88i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 72i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 72i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l54, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l54, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l54, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l54, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l54, 48u32, 8390880615077987104i64)?;
            ops::i64_store(vm, 0, l54, 56u32, 7453010373643559748i64)?;
            ops::i64_store(vm, 0, l54, 64u32, 6566368599027969876i64)?;
            ops::i64_store(vm, 0, l54, 72u32, 2332133905960957043i64)?;
            ops::i64_store(vm, 0, l54, 80u32, 8389754676633367137i64)?;
            let __t4 = l54;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l37, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l55 = s_i32_2;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l1, l37, l55, host)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l57 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l57)?;
                    ops::i32_store(vm, 0, l61, 4u32, l59)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
            l37 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l37, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l64, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l64, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l64, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l64, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l64, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l64, 48u32, 8026294645344791925i64)?;
            ops::i64_store(vm, 0, l64, 56u32, 7935469461478405230i64)?;
            ops::i64_store(vm, 0, l64, 64u32, 8391722768137527407i64)?;
            ops::i64_store(vm, 0, l64, 72u32, 7741533966962549345i64)?;
            ops::i32_store8(vm, 0, l64, 80u32, 101i32)?;
            ops::i32_store8(vm, 0, l64, 81u32, 110i32)?;
            ops::i32_store8(vm, 0, l64, 82u32, 115i32)?;
            let __t5 = l64;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t5);
        } else {
        }
    }
    l65 = 1114112i64;
    l66 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l67 = s_i32_2;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l63, 0i64, l67, host)?;
    l68 = s_i32_0;
    l70 = 1114753i64;
    l71 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l72 = s_i32_1;
    ops::i64_store(vm, 0, l72, 0u32, l70)?;
    ops::i64_store(vm, 0, l72, 8u32, l71)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l68, l72, host)?;
    l69 = s_i32_0;
    'blk_16: {
        if ops::i32_eqz(l69) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l68, host)?;
            l73 = 8589934592i64;
            l74 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_1;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, l75, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l76 = 1114753i64;
            l77 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_2;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l68, l78, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_18: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    l82 = l81;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l80)?;
                    ops::i32_store(vm, 0, l84, 4u32, l82)?;
                    ops::i32_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 5u32)?;
            l69 = s_i32_0;
        } else {
        }
    }
    'blk_19: {
        if l69 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l86 = s_i32_0;
            l87 = 1114753i64;
            l88 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l89 = s_i32_1;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l86, l89, host)?;
            l90 = l63;
            l91 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l92 = ops::i64_extend_i32_u(s_i32_0);
            'blk_20: {
                if ops::i64_le_u(l91, l92) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l90, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l92, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l93 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l90, l91, l92, host)?;
                    l94 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                    s_i32_0 = l95;
                } else {
                    l96 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    l98 = l97;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store8(vm, 0, l99, 0u32, l96)?;
                    ops::i32_store(vm, 0, l99, 4u32, l98)?;
                    s_i32_0 = l99;
                }
            }
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                    l101 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l86, l101, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l86, host)?;
            l102 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l102, 0i64, host)?;
            l103 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
            'blk_23: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                    l104 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l1, host)?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l106 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                            l108 = l107;
                            s_i32_0 = ops::i32_load(vm, 0, l105, 12u32)?;
                            l109 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, l106)?;
                            ops::i32_store(vm, 0, l110, 4u32, l108)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l110, 8u32, l109)?;
                            l111 = l110;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l111));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l105, 8u32)?;
                    l112 = s_i32_0;
                    l113 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l112, 4u32)?;
                    'blk_25: {
                        if ops::i64_lt_u(l113, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l114 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l112, l113, host)?;
                            l115 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store8(vm, 0, l116, 0u32, l114)?;
                            ops::i32_store(vm, 0, l116, 4u32, l115)?;
                            s_i32_0 = l116;
                        } else {
                            l117 = 0i32;
                            l118 = 0i64;
                            l119 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l120 = s_i32_0;
                            ops::i64_store(vm, 0, l120, 0u32, l118)?;
                            ops::i64_store(vm, 0, l120, 8u32, l119)?;
                            l121 = l120;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store8(vm, 0, l122, 0u32, l117)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l122, 4u32, l121)?;
                            s_i32_0 = l122;
                        }
                    }
                    l123 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                            l124 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, s_i32_0, l124, host)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 85i32, host)?;
                                    l125 = s_i32_0;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 69i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 69i32)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l125, 16u32, 8026576111581163081i64)?;
                                    ops::i64_store(vm, 0, l125, 24u32, 4909051611330737507i64)?;
                                    ops::i64_store(vm, 0, l125, 32u32, 7597607967075475555i64)?;
                                    ops::i64_store(vm, 0, l125, 40u32, 7234299854336630894i64)?;
                                    ops::i64_store(vm, 0, l125, 48u32, 7311146993687011443i64)?;
                                    ops::i64_store(vm, 0, l125, 56u32, 2334102031857971232i64)?;
                                    ops::i64_store(vm, 0, l125, 64u32, 7431059667674167635i64)?;
                                    ops::i64_store(vm, 0, l125, 72u32, 7020675452145525106i64)?;
                                    ops::i32_store8(vm, 0, l125, 80u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l125, 81u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l125, 82u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l125, 83u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l125, 84u32, 116i32)?;
                                    let __t6 = l125;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t6);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l126 = l63;
                    vm.deduct_1(host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l104, 8u32)?;
                    l127 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    l128 = ops::i64_extend_i32_u(s_i32_0);
                    'blk_28: {
                        if ops::i64_le_u(l127, l128) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l126, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l128, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_29: {
                        if s_i32_0 != 0 {
                            l129 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l126, l127, l128, host)?;
                            l130 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l131 = s_i32_0;
                            ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                            ops::i32_store(vm, 0, l131, 4u32, l130)?;
                            s_i32_0 = l131;
                        } else {
                            l132 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l133 = s_i32_0;
                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                            l134 = l133;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l135 = s_i32_0;
                            ops::i32_store8(vm, 0, l135, 0u32, l132)?;
                            ops::i32_store(vm, 0, l135, 4u32, l134)?;
                            s_i32_0 = l135;
                        }
                    }
                    l136 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l136, 0u32)?;
                    'blk_30: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
                            l137 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l137, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                            s_i32_0 = l138;
                        }
                    }
                    l63 = s_i32_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
                    'blk_31: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 75i32, host)?;
                            l139 = s_i32_0;
                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                            ops::i32_store(vm, 0, l139, 4u32, 59i32)?;
                            ops::i32_store(vm, 0, l139, 8u32, 59i32)?;
                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l139, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l139, 24u32, 2334956330749617516i64)?;
                            ops::i64_store(vm, 0, l139, 32u32, 8315162648046563419i64)?;
                            ops::i64_store(vm, 0, l139, 40u32, 7957695015410037347i64)?;
                            ops::i64_store(vm, 0, l139, 48u32, 7306080439996325981i64)?;
                            ops::i64_store(vm, 0, l139, 56u32, 2338605601487156256i64)?;
                            ops::i64_store(vm, 0, l139, 64u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l139, 72u32, 101i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l139, 73u32, 110i32)?;
                            ops::i32_store8(vm, 0, l139, 74u32, 116i32)?;
                            let __t7 = l139;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t7);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l103, 8u32)?;
                            l140 = s_i32_0;
                            l141 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l142 = s_i32_0;
                            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                            l143 = l142;
                            l144 = l140;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store(vm, 0, l145, 0u32, l141)?;
                            ops::i32_store(vm, 0, l145, 4u32, l143)?;
                            ops::i32_store(vm, 0, l145, 8u32, l144)?;
                            l146 = l145;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l146));
                        }
                    }
                    vm.deduct_1(host)?;
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            'blk_32: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 78i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                    ops::i32_store(vm, 0, l147, 4u32, 62i32)?;
                    ops::i32_store(vm, 0, l147, 8u32, 62i32)?;
                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l147, 16u32, 4909051572709908820i64)?;
                    ops::i64_store(vm, 0, l147, 24u32, 7308626840223228003i64)?;
                    ops::i64_store(vm, 0, l147, 32u32, 7022359143660942446i64)?;
                    ops::i64_store(vm, 0, l147, 40u32, 8749489599638892137i64)?;
                    ops::i64_store(vm, 0, l147, 48u32, 7232620925712097568i64)?;
                    ops::i64_store(vm, 0, l147, 56u32, 7598822069473866597i64)?;
                    ops::i64_store(vm, 0, l147, 64u32, 7935452968665509487i64)?;
                    ops::i32_store8(vm, 0, l147, 72u32, 111i32)?;
                    ops::i32_store8(vm, 0, l147, 73u32, 32i32)?;
                    ops::i32_store8(vm, 0, l147, 74u32, 98i32)?;
                    ops::i32_store8(vm, 0, l147, 75u32, 111i32)?;
                    ops::i32_store8(vm, 0, l147, 76u32, 100i32)?;
                    ops::i32_store8(vm, 0, l147, 77u32, 121i32)?;
                    let __t8 = l147;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t8);
                } else {
                }
            }
        } else {
        }
    }
    l148 = 1114112i64;
    l149 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l150 = s_i32_2;
    ops::i64_store(vm, 0, l150, 0u32, l148)?;
    ops::i64_store(vm, 0, l150, 8u32, l149)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l63, 0i64, l150, host)?;
    l151 = s_i32_0;
    l152 = 1116039i64;
    l153 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l154 = s_i32_1;
    ops::i64_store(vm, 0, l154, 0u32, l152)?;
    ops::i64_store(vm, 0, l154, 8u32, l153)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l151, l154, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l63, host)?;
        }
    }
    'blk_34: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l1, l63, host)?;
            l155 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 4u32)?;
            'blk_35: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l156 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                    l158 = l157;
                    s_i32_0 = ops::i32_load(vm, 0, l155, 8u32)?;
                    l159 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l160 = s_i32_0;
                    ops::i32_store(vm, 0, l160, 0u32, l156)?;
                    ops::i32_store(vm, 0, l160, 4u32, l158)?;
                    ops::i32_store(vm, 0, l160, 8u32, l159)?;
                    l161 = l160;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l161));
                } else {
                }
            }
            l162 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l155, 8u32)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, l162)?;
            ops::i32_store(vm, 0, l166, 4u32, l163)?;
            ops::i32_store(vm, 0, l166, 8u32, l165)?;
            vm.deduct_1(host)?;
            l167 = l166;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    'blk_36: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l1, l151, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, s_i32_0, host)?;
            l168 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l168, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l169 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = ops::i32_load(vm, 0, l168, 8u32)?;
                    l172 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l173 = s_i32_0;
                    ops::i32_store(vm, 0, l173, 0u32, l169)?;
                    ops::i32_store(vm, 0, l173, 4u32, l171)?;
                    ops::i32_store(vm, 0, l173, 8u32, l172)?;
                    l174 = l173;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l174));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l168, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l1, s_i32_1, host)?;
                    l175 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l175, 4u32)?;
                    'blk_39: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l176 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l177 = s_i32_0;
                            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                            l178 = l177;
                            s_i32_0 = ops::i32_load(vm, 0, l175, 8u32)?;
                            l179 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l180 = s_i32_0;
                            ops::i32_store(vm, 0, l180, 0u32, l176)?;
                            ops::i32_store(vm, 0, l180, 4u32, l178)?;
                            ops::i32_store(vm, 0, l180, 8u32, l179)?;
                            l181 = l180;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l181));
                        } else {
                        }
                    }
                    l182 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l175, 8u32)?;
                    l183 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l184 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                    l185 = l184;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l186 = s_i32_0;
                    ops::i32_store(vm, 0, l186, 0u32, l182)?;
                    ops::i32_store(vm, 0, l186, 4u32, l183)?;
                    ops::i32_store(vm, 0, l186, 8u32, l185)?;
                    l187 = l186;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l187));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l1, l151, host)?;
    l188 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l188, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l188, 4u32)?;
    'blk_40: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l189 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l190 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            l191 = l190;
            s_i32_0 = ops::i32_load(vm, 0, l188, 12u32)?;
            l192 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l193 = s_i32_0;
            ops::i32_store(vm, 0, l193, 0u32, l189)?;
            ops::i32_store(vm, 0, l193, 4u32, l191)?;
            ops::i32_store(vm, 0, l193, 8u32, l192)?;
            l194 = l193;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l194));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
    l195 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l195, s_i32_1, host)?;
    'blk_41: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l1, l63, host)?;
            l196 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l196, 4u32)?;
            'blk_42: {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l1, host)?;
    vm.deduct_1(host)?;
    l209 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l209, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l209, 4u32)?;
    'blk_43: {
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
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_44: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 80i32, host)?;
            l216 = s_i32_0;
            ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
            ops::i32_store(vm, 0, l216, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l216, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l216, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l216, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l216, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l216, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l216, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l216, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l216, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l216, 72u32, 8390039475830484595i64)?;
            let __t9 = l216;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t9);
        } else {
        }
    }
    l217 = 1116039i64;
    l218 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l219 = s_i32_2;
    ops::i64_store(vm, 0, l219, 0u32, l217)?;
    ops::i64_store(vm, 0, l219, 8u32, l218)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 30usize, l1, l195, l219, host)?;
    l220 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l220, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l220, 4u32)?;
    'blk_45: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l221 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l222 = s_i32_0;
            ops::i32_store(vm, 0, l222, 0u32, ops::i32_add(l222, 16i32))?;
            ops::i32_store(vm, 0, l222, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l222, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l222, 12u32, 1i32)?;
            l223 = l222;
            s_i32_0 = ops::i32_load(vm, 0, l220, 12u32)?;
            l224 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l225 = s_i32_0;
            ops::i32_store(vm, 0, l225, 0u32, l221)?;
            ops::i32_store(vm, 0, l225, 4u32, l223)?;
            ops::i32_store(vm, 0, l225, 8u32, l224)?;
            l226 = l225;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l226));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l220, 8u32)?;
    l227 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l229 = s_i32_0;
    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
    l228 = l229;
    s_i32_0 = ops::i32_load(vm, 0, l227, 4u32)?;
    'blk_46: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, l1, host)?;
            l230 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l230, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l230, 4u32)?;
            'blk_47: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l231 = 1i32;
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
            l228 = s_i32_0;
            l237 = 1116039i64;
            l238 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l239 = s_i32_3;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l239, 0u32, l237)?;
            ops::i64_store(vm, 0, l239, 8u32, l238)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 32usize, l1, l228, l195, l239, host)?;
            l240 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l240, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l240, 4u32)?;
            'blk_48: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l241 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l242 = s_i32_0;
                    ops::i32_store(vm, 0, l242, 0u32, ops::i32_add(l242, 16i32))?;
                    ops::i32_store(vm, 0, l242, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l242, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l242, 12u32, 1i32)?;
                    l243 = l242;
                    s_i32_0 = ops::i32_load(vm, 0, l240, 12u32)?;
                    l244 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, l241)?;
                    ops::i32_store(vm, 0, l245, 4u32, l243)?;
                    ops::i32_store(vm, 0, l245, 8u32, l244)?;
                    l246 = l245;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l246));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l240, 8u32)?;
            l227 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l227, 4u32)?;
    'blk_49: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l247 = s_i32_0;
            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
            ops::i32_store(vm, 0, l247, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l247, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l247, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l247, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l247, 32u32, 8391736016636110196i64)?;
            ops::i64_store(vm, 0, l247, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l247, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l247, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l247, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l247, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l247, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l247, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l247, 82u32, 116i32)?;
            let __t10 = l247;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t10);
        } else {
        }
    }
    l248 = l63;
    l249 = l227;
    s_i32_0 = ops::i32_load(vm, 0, l249, 0u32)?;
    l250 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l249, 4u32)?;
    l251 = s_i32_0;
    l252 = 0i32;
    'blk_50: {
        'blk_51: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l252, l251) != 0 {
                break 'blk_50;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l250, ops::i32_mul(l252, 4i32)), 0u32)?;
            l253 = s_i32_0;
            'blk_52: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l248, host)?;
                l254 = s_i32_0;
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l254, 0i64, s_i32_2, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                l255 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l253, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                l256 = ops::i32_eq(s_i32_0, 1927i32);
                l257 = ops::i32_eq(l255, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l253, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                l258 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_53: {
                    if ops::i32_eq(l255, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l255, 2192i32);
                    }
                }
                l259 = s_i32_0;
                l260 = l248;
                'blk_54: {
                    if l256 != 0 {
                        s_i32_0 = l257;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_55: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l1, l248, 0i32, host)?;
                        l261 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l261, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l261, 4u32)?;
                        'blk_56: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l262 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l263 = s_i32_0;
                                ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                                ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                                l264 = l263;
                                s_i32_0 = ops::i32_load(vm, 0, l261, 8u32)?;
                                l265 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l266 = s_i32_0;
                                ops::i32_store(vm, 0, l266, 0u32, l262)?;
                                ops::i32_store(vm, 0, l266, 4u32, l264)?;
                                ops::i32_store(vm, 0, l266, 8u32, l265)?;
                                l267 = l266;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l267));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l261, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l1, s_i32_1, host)?;
                        l268 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l268, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l268, 4u32)?;
                        'blk_57: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l269 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l270 = s_i32_0;
                                ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                                ops::i32_store(vm, 0, l270, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l270, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                                l271 = l270;
                                s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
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
                        l260 = s_i32_0;
                    } else {
                        'blk_58: {
                            if l258 != 0 {
                                s_i32_0 = l259;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_59: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l1, l248, 1i32, host)?;
                                l275 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l275, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l275, 4u32)?;
                                'blk_60: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l276 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l277 = s_i32_0;
                                        ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                                        ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                                        l278 = l277;
                                        s_i32_0 = ops::i32_load(vm, 0, l275, 8u32)?;
                                        l279 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l280 = s_i32_0;
                                        ops::i32_store(vm, 0, l280, 0u32, l276)?;
                                        ops::i32_store(vm, 0, l280, 4u32, l278)?;
                                        ops::i32_store(vm, 0, l280, 8u32, l279)?;
                                        l281 = l280;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l281));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l275, 8u32)?;
                                l260 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l253, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i32, host)?;
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l253, 19u32)?;
                        'blk_62: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l253, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l1, s_i32_1, l260, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l253, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l1, s_i32_1, l260, host)?;
                            }
                        }
                        l282 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l282, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l282, 4u32)?;
                        'blk_63: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l283 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l284 = s_i32_0;
                                ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
                                ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
                                l285 = l284;
                                s_i32_0 = ops::i32_load(vm, 0, l282, 8u32)?;
                                l286 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l287 = s_i32_0;
                                ops::i32_store(vm, 0, l287, 0u32, l283)?;
                                ops::i32_store(vm, 0, l287, 4u32, l285)?;
                                ops::i32_store(vm, 0, l287, 8u32, l286)?;
                                l288 = l287;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l288));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l282, 8u32)?;
                        l248 = s_i32_0;
                    } else {
                        l289 = 0i32;
                        l290 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l292 = s_i32_0;
                        ops::i32_store(vm, 0, l292, 0u32, ops::i32_add(l292, 16i32))?;
                        ops::i32_store(vm, 0, l292, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l292, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l292, 12u32, 1i32)?;
                        l291 = l292;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l294 = s_i32_0;
                        ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
                        ops::i32_store(vm, 0, l294, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l294, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
                        l293 = l294;
                        l295 = l227;
                        s_i32_0 = ops::i32_load(vm, 0, l295, 0u32)?;
                        l296 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l295, 4u32)?;
                        l297 = s_i32_0;
                        l298 = 0i32;
                        'blk_64: {
                            'blk_65: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l298, l297) != 0 {
                                    break 'blk_64;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l296, ops::i32_mul(l298, 4i32)), 0u32)?;
                                l299 = s_i32_0;
                                'blk_66: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l299, 18u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i32, host)?;
                                    'blk_67: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l299, 17u32)?;
                                            'blk_68: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l299, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                                                    'blk_69: {
                                                        if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l299, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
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
                                    'blk_70: {
                                        if s_i32_0 != 0 {
                                            l289 = 1i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l299, 19u32)?;
                                            l290 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l299, 20u32)?;
                                            l291 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l299, 24u32)?;
                                            l293 = s_i32_0;
                                            break 'blk_64;
                                        } else {
                                        }
                                    }
                                }
                                l298 = ops::i32_add(l298, 1i32);
                                continue 'blk_65;
                                break 'blk_65;
                            }
                        }
                        'blk_71: {
                            if ops::i32_eqz(l289) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l228, 4u32)?;
                                'blk_72: {
                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, l1, host)?;
                                        l300 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l300, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l300, 4u32)?;
                                        'blk_73: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l301 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l302 = s_i32_0;
                                                ops::i32_store(vm, 0, l302, 0u32, ops::i32_add(l302, 16i32))?;
                                                ops::i32_store(vm, 0, l302, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l302, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l302, 12u32, 1i32)?;
                                                l303 = l302;
                                                vm.deduct_1(host)?;
                                                s_i32_0 = ops::i32_load(vm, 0, l300, 12u32)?;
                                                l304 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                l305 = s_i32_0;
                                                ops::i32_store(vm, 0, l305, 0u32, l301)?;
                                                ops::i32_store(vm, 0, l305, 4u32, l303)?;
                                                ops::i32_store(vm, 0, l305, 8u32, l304)?;
                                                l306 = l305;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l306));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l300, 8u32)?;
                                        l228 = s_i32_0;
                                    } else {
                                    }
                                }
                                l307 = l228;
                                s_i32_0 = ops::i32_load(vm, 0, l307, 0u32)?;
                                l308 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l307, 4u32)?;
                                l309 = s_i32_0;
                                l310 = 0i32;
                                'blk_74: {
                                    'blk_75: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l310, l309) != 0 {
                                            break 'blk_74;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l308, ops::i32_mul(l310, 4i32)), 0u32)?;
                                        l311 = s_i32_0;
                                        'blk_76: {
                                            s_i32_0 = ops::i32_load(vm, 0, l311, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                                            'blk_77: {
                                                if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l311, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_78: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l311, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l1, s_i32_1, host)?;
                                                    l312 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l312, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l312, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 2i32, host)?;
                                                    'blk_79: {
                                                        if s_i32_0 != 0 {
                                                            l313 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l314 = s_i32_0;
                                                            ops::i32_store(vm, 0, l314, 0u32, ops::i32_add(l314, 16i32))?;
                                                            ops::i32_store(vm, 0, l314, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l314, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l314, 12u32, 1i32)?;
                                                            l315 = l314;
                                                            s_i32_0 = ops::i32_load(vm, 0, l312, 8u32)?;
                                                            l316 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l317 = s_i32_0;
                                                            ops::i32_store(vm, 0, l317, 0u32, l313)?;
                                                            ops::i32_store(vm, 0, l317, 4u32, l315)?;
                                                            ops::i32_store(vm, 0, l317, 8u32, l316)?;
                                                            l318 = l317;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l318));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l312, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 1i32, host)?;
                                                    'blk_80: {
                                                        if s_i32_0 != 0 {
                                                            l289 = 1i32;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l312, 5u32)?;
                                                            l290 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l312, 8u32)?;
                                                            l291 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l312, 12u32)?;
                                                            l293 = s_i32_0;
                                                            break 'blk_74;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l310 = ops::i32_add(l310, 1i32);
                                        continue 'blk_75;
                                        break 'blk_75;
                                    }
                                }
                            } else {
                            }
                        }
                        'blk_81: {
                            if ops::i32_eqz(l289) != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 81i32, host)?;
                                l319 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l319, 0u32, ops::i32_add(l319, 16i32))?;
                                ops::i32_store(vm, 0, l319, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l319, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l319, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l319, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l319, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l319, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l319, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l319, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l319, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l319, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l319, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l319, 80u32, 116i32)?;
                                let __t11 = l319;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l253, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, s_i32_0, host)?;
                        l320 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l1, l320, 0i32, host)?;
                        l321 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l321, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l321, 4u32)?;
                        'blk_82: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l322 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l323 = s_i32_0;
                                ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
                                ops::i32_store(vm, 0, l323, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l323, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
                                l324 = l323;
                                s_i32_0 = ops::i32_load(vm, 0, l321, 8u32)?;
                                l325 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l326 = s_i32_0;
                                ops::i32_store(vm, 0, l326, 0u32, l322)?;
                                ops::i32_store(vm, 0, l326, 4u32, l324)?;
                                ops::i32_store(vm, 0, l326, 8u32, l325)?;
                                l327 = l326;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l327));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l321, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l1, s_i32_1, host)?;
                        l328 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l328, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l328, 4u32)?;
                        'blk_83: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l329 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l330 = s_i32_0;
                                ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
                                ops::i32_store(vm, 0, l330, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l330, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
                                l331 = l330;
                                s_i32_0 = ops::i32_load(vm, 0, l328, 8u32)?;
                                l332 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l333 = s_i32_0;
                                ops::i32_store(vm, 0, l333, 0u32, l329)?;
                                ops::i32_store(vm, 0, l333, 4u32, l331)?;
                                ops::i32_store(vm, 0, l333, 8u32, l332)?;
                                l334 = l333;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l334));
                            } else {
                            }
                        }
                        'blk_84: {
                            if l290 != 0 {
                                s_i32_2 = ops::i32_load(vm, 0, l328, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 39usize, l1, l293, s_i32_2, host)?;
                            } else {
                                s_i32_2 = ops::i32_load(vm, 0, l328, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 40usize, l1, l291, s_i32_2, host)?;
                            }
                        }
                        l335 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l335, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l335, 4u32)?;
                        'blk_85: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l336 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l337 = s_i32_0;
                                ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
                                ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
                                l338 = l337;
                                s_i32_0 = ops::i32_load(vm, 0, l335, 12u32)?;
                                l339 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l340 = s_i32_0;
                                ops::i32_store(vm, 0, l340, 0u32, l336)?;
                                ops::i32_store(vm, 0, l340, 4u32, l338)?;
                                ops::i32_store(vm, 0, l340, 8u32, l339)?;
                                l341 = l340;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l341));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l335, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l1, s_i32_1, l260, host)?;
                        l342 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l342, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l342, 4u32)?;
                        'blk_86: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l343 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l344 = s_i32_0;
                                ops::i32_store(vm, 0, l344, 0u32, ops::i32_add(l344, 16i32))?;
                                ops::i32_store(vm, 0, l344, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l344, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l344, 12u32, 1i32)?;
                                l345 = l344;
                                s_i32_0 = ops::i32_load(vm, 0, l342, 8u32)?;
                                l346 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l347 = s_i32_0;
                                ops::i32_store(vm, 0, l347, 0u32, l343)?;
                                ops::i32_store(vm, 0, l347, 4u32, l345)?;
                                ops::i32_store(vm, 0, l347, 8u32, l346)?;
                                l348 = l347;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l348));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l342, 8u32)?;
                        l248 = s_i32_0;
                    }
                }
            }
            l252 = ops::i32_add(l252, 1i32);
            continue 'blk_51;
            break 'blk_51;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l248, 4u32)?;
    l349 = ops::i64_extend_i32_u(s_i32_0);
    'blk_87: {
        if ops::i64_ge_u(l349, 2i64) != 0 {
            l350 = 1114112i64;
            l351 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l352 = s_i32_2;
            ops::i64_store(vm, 0, l352, 0u32, l350)?;
            ops::i64_store(vm, 0, l352, 8u32, l351)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l248, 0i64, l352, host)?;
            l353 = 1116039i64;
            l354 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l355 = s_i32_1;
            ops::i64_store(vm, 0, l355, 0u32, l353)?;
            ops::i64_store(vm, 0, l355, 8u32, l354)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l355, host)?;
            'blk_88: {
                if s_i32_0 != 0 {
                    l356 = 1114112i64;
                    l357 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l358 = s_i32_2;
                    ops::i64_store(vm, 0, l358, 0u32, l356)?;
                    ops::i64_store(vm, 0, l358, 8u32, l357)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l248, ops::i64_sub(l349, 1i64), l358, host)?;
                    l359 = 1116040i64;
                    l360 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l361 = s_i32_1;
                    ops::i64_store(vm, 0, l361, 0u32, l359)?;
                    ops::i64_store(vm, 0, l361, 8u32, l360)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l361, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_89: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l248, host)?;
        }
    }
    l362 = s_i32_0;
    'blk_90: {
        if ops::i32_eqz(l362) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 87i32, host)?;
            l363 = s_i32_0;
            ops::i32_store(vm, 0, l363, 0u32, ops::i32_add(l363, 16i32))?;
            ops::i32_store(vm, 0, l363, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l363, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l363, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l363, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l363, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l363, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l363, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l363, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l363, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l363, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l363, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l363, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l363, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l363, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l363, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l363, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l363, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l363, 86u32, 41i32)?;
            let __t12 = l363;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l1, l248, host)?;
    l364 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l364, 4u32)?;
    'blk_91: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l365 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l366 = s_i32_0;
            ops::i32_store(vm, 0, l366, 0u32, ops::i32_add(l366, 16i32))?;
            ops::i32_store(vm, 0, l366, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l366, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l366, 12u32, 1i32)?;
            l367 = l366;
            s_i32_0 = ops::i32_load(vm, 0, l364, 8u32)?;
            l368 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l369 = s_i32_0;
            ops::i32_store(vm, 0, l369, 0u32, l365)?;
            ops::i32_store(vm, 0, l369, 4u32, l367)?;
            ops::i32_store(vm, 0, l369, 8u32, l368)?;
            l370 = l369;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l370));
        } else {
        }
    }
    l371 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l364, 8u32)?;
    l372 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l373 = s_i32_0;
    ops::i32_store(vm, 0, l373, 0u32, ops::i32_add(l373, 16i32))?;
    ops::i32_store(vm, 0, l373, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l373, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l373, 12u32, 1i32)?;
    l374 = l373;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l375 = s_i32_0;
    ops::i32_store(vm, 0, l375, 0u32, l371)?;
    ops::i32_store(vm, 0, l375, 4u32, l372)?;
    ops::i32_store(vm, 0, l375, 8u32, l374)?;
    l376 = l375;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l376));
    }

    #[inline(never)]
    pub fn f_f5e03bc478c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f5e03bc478c6_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c11aa2594200(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l4, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l4, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l2, 1i64);
                    'blk_5: {
                        if ops::i64_lt_u(l5, l1) != 0 {
                            s_i64_0 = ops::i64_add(l5, 1i64);
                        } else {
                            s_i64_0 = l5;
                        }
                    }
                    l2 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l4, 203i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_7;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l6 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_9: {
                                if ops::i32_eq(l6, 204i32) != 0 {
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
                if ops::i32_eq(l4, 6i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_11;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l7 = s_i32_0;
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l7, 7i32) != 0 {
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
                if ops::i32_eq(l4, 270i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l2, l1)) != 0 {
                                break 'blk_15;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l2, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            l8 = s_i32_0;
                            'blk_17: {
                                if ops::i32_eq(l8, 255i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l8, 2239i32);
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    l9 = ops::i64_add(l2, 1i64);
                                    'blk_19: {
                                        if ops::i64_lt_u(l9, l1) != 0 {
                                            s_i64_0 = ops::i64_add(l9, 1i64);
                                        } else {
                                            s_i64_0 = l9;
                                        }
                                    }
                                    l2 = s_i64_0;
                                    continue 'blk_16;
                                } else {
                                }
                            }
                            l2 = ops::i64_add(l2, 1i64);
                            'blk_20: {
                                if ops::i32_eq(l8, 271i32) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_21: {
                if ops::i32_ne(l4, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l4, host)?;
                    'blk_22: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l10 = 1i32;
                            return Ok(l10);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_23: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
                    'blk_24: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l12 = 1i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                    l2 = ops::i64_add(l2, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    return Ok(l14);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l13, s_i32_1, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l13, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_27: {
                if s_i32_0 != 0 {
                    l15 = 1i32;
                    return Ok(l15);
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 0i32;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_8f532dff38b7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l238: i64 = 0i64;
    let mut l239: i64 = 0i64;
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
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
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
    let mut l370: i64 = 0i64;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i32 = 0i32;
    let mut l377: i64 = 0i64;
    let mut l378: i64 = 0i64;
    let mut l379: i32 = 0i32;
    let mut l380: i64 = 0i64;
    let mut l381: i64 = 0i64;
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
    let mut l397: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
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
    l238 = 1116039i64;
    l239 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l240 = s_i32_2;
    ops::i64_store(vm, 0, l240, 0u32, l238)?;
    ops::i64_store(vm, 0, l240, 8u32, l239)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l1, l216, l240, host)?;
    l241 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l241, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l241, 4u32)?;
    'blk_61: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l242 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l243 = s_i32_0;
            ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
            ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
            l244 = l243;
            s_i32_0 = ops::i32_load(vm, 0, l241, 12u32)?;
            l245 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l246 = s_i32_0;
            ops::i32_store(vm, 0, l246, 0u32, l242)?;
            ops::i32_store(vm, 0, l246, 4u32, l244)?;
            ops::i32_store(vm, 0, l246, 8u32, l245)?;
            l247 = l246;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l247));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l241, 8u32)?;
    l248 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l250 = s_i32_0;
    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
    l249 = l250;
    s_i32_0 = ops::i32_load(vm, 0, l248, 4u32)?;
    'blk_62: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l1, host)?;
            l251 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
            'blk_63: {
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
            l249 = s_i32_0;
            l258 = 1116039i64;
            l259 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l260 = s_i32_3;
            ops::i64_store(vm, 0, l260, 0u32, l258)?;
            ops::i64_store(vm, 0, l260, 8u32, l259)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 38usize, l1, l249, l216, l260, host)?;
            l261 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l261, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l261, 4u32)?;
            'blk_64: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l262 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l263 = s_i32_0;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    l264 = l263;
                    s_i32_0 = ops::i32_load(vm, 0, l261, 12u32)?;
                    l265 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l266 = s_i32_0;
                    ops::i32_store(vm, 0, l266, 0u32, l262)?;
                    ops::i32_store(vm, 0, l266, 4u32, l264)?;
                    ops::i32_store(vm, 0, l266, 8u32, l265)?;
                    vm.deduct_1(host)?;
                    l267 = l266;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l267));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l261, 8u32)?;
            l248 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l248, 4u32)?;
    'blk_65: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l268 = s_i32_0;
            ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
            ops::i32_store(vm, 0, l268, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l268, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l268, 16u32, 8532478939210215246i64)?;
            ops::i64_store(vm, 0, l268, 24u32, 8243124909658808421i64)?;
            ops::i64_store(vm, 0, l268, 32u32, 8391736016636110196i64)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l268, 40u32, 7142834830620061289i64)?;
            ops::i64_store(vm, 0, l268, 48u32, 8462094514329837928i64)?;
            ops::i64_store(vm, 0, l268, 56u32, 8742366960238486638i64)?;
            ops::i64_store(vm, 0, l268, 64u32, 7021788157996004467i64)?;
            ops::i64_store(vm, 0, l268, 72u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l268, 80u32, 104i32)?;
            ops::i32_store8(vm, 0, l268, 81u32, 111i32)?;
            ops::i32_store8(vm, 0, l268, 82u32, 116i32)?;
            let __t10 = l268;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t10);
        } else {
        }
    }
    l269 = l84;
    l270 = l248;
    s_i32_0 = ops::i32_load(vm, 0, l270, 0u32)?;
    l271 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l270, 4u32)?;
    l272 = s_i32_0;
    l273 = 0i32;
    'blk_66: {
        'blk_67: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l273, l272) != 0 {
                break 'blk_66;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l271, ops::i32_mul(l273, 4i32)), 0u32)?;
            l274 = s_i32_0;
            'blk_68: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l269, host)?;
                l275 = s_i32_0;
                s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l275, 0i64, s_i32_2, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l276 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l274, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l277 = ops::i32_eq(s_i32_0, 1927i32);
                l278 = ops::i32_eq(l276, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l274, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l279 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_69: {
                    if ops::i32_eq(l276, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l276, 2192i32);
                    }
                }
                l280 = s_i32_0;
                l281 = l269;
                'blk_70: {
                    if l277 != 0 {
                        s_i32_0 = l278;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_71: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 39usize, l1, l269, 0i32, host)?;
                        l282 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l282, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l282, 4u32)?;
                        'blk_72: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l283 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l284 = s_i32_0;
                                ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
                                ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
                                l285 = l284;
                                s_i32_0 = ops::i32_load(vm, 0, l282, 8u32)?;
                                l286 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l287 = s_i32_0;
                                ops::i32_store(vm, 0, l287, 0u32, l283)?;
                                ops::i32_store(vm, 0, l287, 4u32, l285)?;
                                ops::i32_store(vm, 0, l287, 8u32, l286)?;
                                l288 = l287;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l288));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l282, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 40usize, l1, s_i32_1, host)?;
                        l289 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l289, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l289, 4u32)?;
                        'blk_73: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l290 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l291 = s_i32_0;
                                ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                                ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                                l292 = l291;
                                s_i32_0 = ops::i32_load(vm, 0, l289, 8u32)?;
                                l293 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l294 = s_i32_0;
                                ops::i32_store(vm, 0, l294, 0u32, l290)?;
                                ops::i32_store(vm, 0, l294, 4u32, l292)?;
                                ops::i32_store(vm, 0, l294, 8u32, l293)?;
                                l295 = l294;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l295));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l289, 8u32)?;
                        l281 = s_i32_0;
                    } else {
                        'blk_74: {
                            if l279 != 0 {
                                s_i32_0 = l280;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 39usize, l1, l269, 1i32, host)?;
                                l296 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l296, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l296, 4u32)?;
                                'blk_76: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l297 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l298 = s_i32_0;
                                        ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
                                        ops::i32_store(vm, 0, l298, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l298, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
                                        l299 = l298;
                                        s_i32_0 = ops::i32_load(vm, 0, l296, 8u32)?;
                                        l300 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l301 = s_i32_0;
                                        ops::i32_store(vm, 0, l301, 0u32, l297)?;
                                        ops::i32_store(vm, 0, l301, 4u32, l299)?;
                                        ops::i32_store(vm, 0, l301, 8u32, l300)?;
                                        l302 = l301;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l302));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l296, 8u32)?;
                                l281 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l274, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 0i32, host)?;
                'blk_77: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l274, 19u32)?;
                        'blk_78: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l274, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 41usize, l1, s_i32_1, l281, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l274, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l1, s_i32_1, l281, host)?;
                            }
                        }
                        l303 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l303, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l303, 4u32)?;
                        'blk_79: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l304 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l305 = s_i32_0;
                                ops::i32_store(vm, 0, l305, 0u32, ops::i32_add(l305, 16i32))?;
                                ops::i32_store(vm, 0, l305, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l305, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l305, 12u32, 1i32)?;
                                l306 = l305;
                                s_i32_0 = ops::i32_load(vm, 0, l303, 8u32)?;
                                l307 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l308 = s_i32_0;
                                ops::i32_store(vm, 0, l308, 0u32, l304)?;
                                ops::i32_store(vm, 0, l308, 4u32, l306)?;
                                ops::i32_store(vm, 0, l308, 8u32, l307)?;
                                l309 = l308;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l309));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l303, 8u32)?;
                        l269 = s_i32_0;
                    } else {
                        l310 = 0i32;
                        l311 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l313 = s_i32_0;
                        ops::i32_store(vm, 0, l313, 0u32, ops::i32_add(l313, 16i32))?;
                        ops::i32_store(vm, 0, l313, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l313, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l313, 12u32, 1i32)?;
                        l312 = l313;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l315 = s_i32_0;
                        ops::i32_store(vm, 0, l315, 0u32, ops::i32_add(l315, 16i32))?;
                        ops::i32_store(vm, 0, l315, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l315, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l315, 12u32, 1i32)?;
                        l314 = l315;
                        l316 = l248;
                        s_i32_0 = ops::i32_load(vm, 0, l316, 0u32)?;
                        l317 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l316, 4u32)?;
                        l318 = s_i32_0;
                        l319 = 0i32;
                        'blk_80: {
                            'blk_81: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l319, l318) != 0 {
                                    break 'blk_80;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l317, ops::i32_mul(l319, 4i32)), 0u32)?;
                                l320 = s_i32_0;
                                'blk_82: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l320, 18u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 0i32, host)?;
                                    'blk_83: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l320, 17u32)?;
                                            'blk_84: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l320, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                                    'blk_85: {
                                                        if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l320, 12u32)?;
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
                                    'blk_86: {
                                        if s_i32_0 != 0 {
                                            l310 = 1i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l320, 19u32)?;
                                            l311 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l320, 20u32)?;
                                            l312 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l320, 24u32)?;
                                            l314 = s_i32_0;
                                            break 'blk_80;
                                        } else {
                                        }
                                    }
                                }
                                l319 = ops::i32_add(l319, 1i32);
                                continue 'blk_81;
                                break 'blk_81;
                            }
                        }
                        'blk_87: {
                            if ops::i32_eqz(l310) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l249, 4u32)?;
                                'blk_88: {
                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l1, host)?;
                                        l321 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l321, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l321, 4u32)?;
                                        'blk_89: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l322 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l323 = s_i32_0;
                                                ops::i32_store(vm, 0, l323, 0u32, ops::i32_add(l323, 16i32))?;
                                                ops::i32_store(vm, 0, l323, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l323, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l323, 12u32, 1i32)?;
                                                l324 = l323;
                                                vm.deduct_1(host)?;
                                                s_i32_0 = ops::i32_load(vm, 0, l321, 12u32)?;
                                                l325 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                l326 = s_i32_0;
                                                ops::i32_store(vm, 0, l326, 0u32, l322)?;
                                                ops::i32_store(vm, 0, l326, 4u32, l324)?;
                                                ops::i32_store(vm, 0, l326, 8u32, l325)?;
                                                l327 = l326;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l327));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l321, 8u32)?;
                                        l249 = s_i32_0;
                                    } else {
                                    }
                                }
                                l328 = l249;
                                s_i32_0 = ops::i32_load(vm, 0, l328, 0u32)?;
                                l329 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l328, 4u32)?;
                                l330 = s_i32_0;
                                l331 = 0i32;
                                'blk_90: {
                                    'blk_91: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l331, l330) != 0 {
                                            break 'blk_90;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l329, ops::i32_mul(l331, 4i32)), 0u32)?;
                                        l332 = s_i32_0;
                                        'blk_92: {
                                            s_i32_0 = ops::i32_load(vm, 0, l332, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                            'blk_93: {
                                                if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l332, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_94: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l332, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l1, s_i32_1, host)?;
                                                    l333 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l333, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l333, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                    'blk_95: {
                                                        if s_i32_0 != 0 {
                                                            l334 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l335 = s_i32_0;
                                                            ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
                                                            ops::i32_store(vm, 0, l335, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l335, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
                                                            l336 = l335;
                                                            s_i32_0 = ops::i32_load(vm, 0, l333, 8u32)?;
                                                            l337 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l338 = s_i32_0;
                                                            ops::i32_store(vm, 0, l338, 0u32, l334)?;
                                                            ops::i32_store(vm, 0, l338, 4u32, l336)?;
                                                            ops::i32_store(vm, 0, l338, 8u32, l337)?;
                                                            l339 = l338;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l339));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l333, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                    'blk_96: {
                                                        if s_i32_0 != 0 {
                                                            l310 = 1i32;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l333, 5u32)?;
                                                            l311 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l333, 8u32)?;
                                                            l312 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l333, 12u32)?;
                                                            l314 = s_i32_0;
                                                            break 'blk_90;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l331 = ops::i32_add(l331, 1i32);
                                        continue 'blk_91;
                                        break 'blk_91;
                                    }
                                }
                            } else {
                            }
                        }
                        'blk_97: {
                            if ops::i32_eqz(l310) != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 81i32, host)?;
                                l340 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l340, 0u32, ops::i32_add(l340, 16i32))?;
                                ops::i32_store(vm, 0, l340, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l340, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l340, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l340, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l340, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l340, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l340, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l340, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l340, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l340, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l340, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l340, 80u32, 116i32)?;
                                let __t11 = l340;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t11);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l274, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, s_i32_0, host)?;
                        l341 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 39usize, l1, l341, 0i32, host)?;
                        l342 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l342, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l342, 4u32)?;
                        'blk_98: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l343 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l344 = s_i32_0;
                                ops::i32_store(vm, 0, l344, 0u32, ops::i32_add(l344, 16i32))?;
                                ops::i32_store(vm, 0, l344, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l344, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l344, 12u32, 1i32)?;
                                l345 = l344;
                                s_i32_0 = ops::i32_load(vm, 0, l342, 8u32)?;
                                l346 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l347 = s_i32_0;
                                ops::i32_store(vm, 0, l347, 0u32, l343)?;
                                ops::i32_store(vm, 0, l347, 4u32, l345)?;
                                ops::i32_store(vm, 0, l347, 8u32, l346)?;
                                l348 = l347;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l348));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l342, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 40usize, l1, s_i32_1, host)?;
                        l349 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l349, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l349, 4u32)?;
                        'blk_99: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l350 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l351 = s_i32_0;
                                ops::i32_store(vm, 0, l351, 0u32, ops::i32_add(l351, 16i32))?;
                                ops::i32_store(vm, 0, l351, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l351, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l351, 12u32, 1i32)?;
                                l352 = l351;
                                s_i32_0 = ops::i32_load(vm, 0, l349, 8u32)?;
                                l353 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l354 = s_i32_0;
                                ops::i32_store(vm, 0, l354, 0u32, l350)?;
                                ops::i32_store(vm, 0, l354, 4u32, l352)?;
                                ops::i32_store(vm, 0, l354, 8u32, l353)?;
                                l355 = l354;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l355));
                            } else {
                            }
                        }
                        'blk_100: {
                            if l311 != 0 {
                                s_i32_2 = ops::i32_load(vm, 0, l349, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l1, l314, s_i32_2, host)?;
                            } else {
                                s_i32_2 = ops::i32_load(vm, 0, l349, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 45usize, l1, l312, s_i32_2, host)?;
                            }
                        }
                        l356 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l356, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l356, 4u32)?;
                        'blk_101: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l357 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l358 = s_i32_0;
                                ops::i32_store(vm, 0, l358, 0u32, ops::i32_add(l358, 16i32))?;
                                ops::i32_store(vm, 0, l358, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l358, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l358, 12u32, 1i32)?;
                                l359 = l358;
                                s_i32_0 = ops::i32_load(vm, 0, l356, 12u32)?;
                                l360 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l361 = s_i32_0;
                                ops::i32_store(vm, 0, l361, 0u32, l357)?;
                                ops::i32_store(vm, 0, l361, 4u32, l359)?;
                                ops::i32_store(vm, 0, l361, 8u32, l360)?;
                                l362 = l361;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l362));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l356, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 41usize, l1, s_i32_1, l281, host)?;
                        l363 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l363, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l363, 4u32)?;
                        'blk_102: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l364 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l365 = s_i32_0;
                                ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
                                ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
                                l366 = l365;
                                s_i32_0 = ops::i32_load(vm, 0, l363, 8u32)?;
                                l367 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l368 = s_i32_0;
                                ops::i32_store(vm, 0, l368, 0u32, l364)?;
                                ops::i32_store(vm, 0, l368, 4u32, l366)?;
                                ops::i32_store(vm, 0, l368, 8u32, l367)?;
                                l369 = l368;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l369));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l363, 8u32)?;
                        l269 = s_i32_0;
                    }
                }
            }
            l273 = ops::i32_add(l273, 1i32);
            continue 'blk_67;
            break 'blk_67;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l269, 4u32)?;
    l370 = ops::i64_extend_i32_u(s_i32_0);
    'blk_103: {
        if ops::i64_ge_u(l370, 2i64) != 0 {
            l371 = 1114112i64;
            l372 = 0i64;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l373 = s_i32_2;
            ops::i64_store(vm, 0, l373, 0u32, l371)?;
            ops::i64_store(vm, 0, l373, 8u32, l372)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l269, 0i64, l373, host)?;
            l374 = 1116039i64;
            l375 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l376 = s_i32_1;
            ops::i64_store(vm, 0, l376, 0u32, l374)?;
            ops::i64_store(vm, 0, l376, 8u32, l375)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l376, host)?;
            'blk_104: {
                if s_i32_0 != 0 {
                    l377 = 1114112i64;
                    l378 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l379 = s_i32_2;
                    ops::i64_store(vm, 0, l379, 0u32, l377)?;
                    ops::i64_store(vm, 0, l379, 8u32, l378)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l269, ops::i64_sub(l370, 1i64), l379, host)?;
                    l380 = 1116040i64;
                    l381 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l382 = s_i32_1;
                    ops::i64_store(vm, 0, l382, 0u32, l380)?;
                    ops::i64_store(vm, 0, l382, 8u32, l381)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l382, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_105: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l269, host)?;
        }
    }
    l383 = s_i32_0;
    vm.deduct_1(host)?;
    'blk_106: {
        if ops::i32_eqz(l383) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 87i32, host)?;
            l384 = s_i32_0;
            ops::i32_store(vm, 0, l384, 0u32, ops::i32_add(l384, 16i32))?;
            ops::i32_store(vm, 0, l384, 4u32, 71i32)?;
            ops::i32_store(vm, 0, l384, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l384, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l384, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l384, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l384, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l384, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l384, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l384, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l384, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l384, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l384, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l384, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l384, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l384, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l384, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l384, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l384, 86u32, 41i32)?;
            let __t12 = l384;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l1, l269, host)?;
    l385 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l385, 4u32)?;
    'blk_107: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l386 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l387 = s_i32_0;
            ops::i32_store(vm, 0, l387, 0u32, ops::i32_add(l387, 16i32))?;
            ops::i32_store(vm, 0, l387, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l387, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l387, 12u32, 1i32)?;
            l388 = l387;
            s_i32_0 = ops::i32_load(vm, 0, l385, 8u32)?;
            l389 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l390 = s_i32_0;
            ops::i32_store(vm, 0, l390, 0u32, l386)?;
            ops::i32_store(vm, 0, l390, 4u32, l388)?;
            ops::i32_store(vm, 0, l390, 8u32, l389)?;
            l391 = l390;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l391));
        } else {
        }
    }
    l392 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l385, 8u32)?;
    l393 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l394 = s_i32_0;
    ops::i32_store(vm, 0, l394, 0u32, ops::i32_add(l394, 16i32))?;
    ops::i32_store(vm, 0, l394, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l394, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l394, 12u32, 1i32)?;
    l395 = l394;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l396 = s_i32_0;
    ops::i32_store(vm, 0, l396, 0u32, l392)?;
    ops::i32_store(vm, 0, l396, 4u32, l393)?;
    ops::i32_store(vm, 0, l396, 8u32, l395)?;
    l397 = l396;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l397));
    }

    #[inline(never)]
    pub fn f_8f532dff38b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8f532dff38b7_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
