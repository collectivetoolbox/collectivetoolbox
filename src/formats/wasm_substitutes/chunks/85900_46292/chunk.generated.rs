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

//! Generated native Rust WebAssembly substitute chunk `85900_46292`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_28cddfc3a5b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1116075i32) != 0 {
            dispatch.call_p_i32_ret_void(vm, c_map, 1usize, 1116075i32, host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_2: {
                if ops::i32_ne(s_i32_0, 1114422i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l1 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l1, 1114374i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    'blk_4: {
                        if ops::i32_ne(s_i32_0, 1114375i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l1, 1114387i32) != 0 {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            l1 = s_i32_0;
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
            l0 = s_i32_0;
            l2 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i32_gt_u(l2, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 47i32, host)?;
                        }
                    }
                    'blk_9: {
                        if ops::i32_ne(l1, 1116074i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    'blk_10: {
                        if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    'blk_11: {
                        if ops::i32_ne(s_i32_0, 1114374i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    'blk_12: {
                        if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    'blk_13: {
                        if ops::i32_ne(s_i32_0, 1114375i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            l1 = s_i32_0;
                            if ops::i32_eq(l1, 1114373i32) != 0 {
                                break 'blk_14;
                            }
                            'blk_16: {
                                if ops::i32_eq(l1, 1114367i32) != 0 {
                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                                    l1 = s_i32_0;
                                }
                            }
                            'blk_17: {
                                if ops::i32_or(ops::i32_lt_s(l1, 0i32), ops::i32_ge_u(l1, 1114112i32)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, host)?;
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    l2 = ops::i32_add(l2, 1i32);
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                    if ops::i32_eq(l1, 1114423i32) != 0 {
                        break 'blk_6;
                    }
                    'blk_18: {
                        if ops::i32_ne(l1, 1114424i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            return Ok(s_i32_0);
        }
    }
    dispatch.call_p_i32_ret_void(vm, c_map, 1usize, 1114623i32, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_19: {
        if ops::i32_ne(s_i32_0, 2228453i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_20: {
        if ops::i32_ne(s_i32_0, 1114422i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_21: {
        if ops::i32_ne(s_i32_0, 1114628i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_22: {
        if ops::i32_ne(s_i32_0, 2228452i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_23: {
        if ops::i32_ne(s_i32_0, 1114625i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l0 = s_i32_0;
    l2 = 0i32;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            'blk_26: {
                if ops::i32_gt_u(l2, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 47i32, host)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_27: {
                if ops::i32_ne(s_i32_0, 1114623i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_28: {
                if ops::i32_ne(s_i32_0, 2228452i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_29: {
                if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_30: {
                if ops::i32_ne(s_i32_0, 1114374i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_31: {
                if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_32: {
                if ops::i32_ne(s_i32_0, 1114375i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                    l1 = s_i32_0;
                    if ops::i32_eq(l1, 1114373i32) != 0 {
                        break 'blk_33;
                    }
                    'blk_35: {
                        if ops::i32_eq(l1, 1114367i32) != 0 {
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
                            l1 = s_i32_0;
                        }
                    }
                    'blk_36: {
                        if ops::i32_or(ops::i32_lt_s(l1, 0i32), ops::i32_ge_u(l1, 1114112i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, host)?;
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            'blk_37: {
                if ops::i32_ne(s_i32_0, 1114624i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            l1 = s_i32_0;
            if ops::i32_eq(l1, 1114423i32) != 0 {
                break 'blk_24;
            }
            'blk_38: {
                if ops::i32_ne(l1, 1114625i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    'blk_39: {
        if ops::i32_ne(s_i32_0, 1114624i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    vm.set_mapped_i32(g_map, 0usize, s_i32_0)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_11bead3a256d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1116075i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            'blk_3: {
                if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1114422i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 2i32), host)?;
            'blk_4: {
                if ops::i32_and(ops::i32_lt_u(ops::i32_add(l3, 2i32), l2), ops::i32_and(ops::i32_eq(s_i32_1, 1114374i32), ops::i32_eq(s_i32_2, 1114375i32))) != 0 {
                    l3 = ops::i32_add(l3, 3i32);
                } else {
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                    'blk_5: {
                        if ops::i32_and(ops::i32_lt_u(l3, l2), ops::i32_eq(s_i32_1, 1114387i32)) != 0 {
                            l3 = ops::i32_add(l3, 1i32);
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    l3 = s_i32_0;
                    'blk_8: {
                        if ops::i32_ge_u(l3, l2) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                    l5 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l5, 1114423i32) != 0 {
                            l3 = ops::i32_add(l3, 1i32);
                            break 'blk_6;
                        }
                    }
                    'blk_10: {
                        if ops::i32_eq(l5, 1114424i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
                            l3 = s_i32_0;
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
                    'blk_11: {
                        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1116074i32)) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, ops::i32_add(l3, 1i32), host)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    'blk_13: {
                        if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l6 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l10, 4i32), host)?;
                    l8 = s_i32_0;
                    l9 = 0i32;
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l9, l10) != 0 {
                                break 'blk_14;
                            }
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l6, l9, host)?;
                            l11 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l6, l9, host)?;
                            'blk_16: {
                                if ops::i32_and(ops::i64_eqz(s_i64_0), ops::i64_le_u(l11, 255i64)) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, ops::i32_wrap_i64(l11), host)?;
                                }
                            }
                            l9 = ops::i32_add(l9, 1i32);
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l8, host)?;
                    l3 = l7;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            vm.set_mapped_i32(g_map, 1usize, l3)?;
            return Ok(1i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
    'blk_18: {
        if ops::i32_or(ops::i32_ne(s_i32_0, 1114623i32), ops::i32_ne(s_i32_1, 2228453i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 2i32), host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_19: {
        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1114422i32)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
    'blk_20: {
        if ops::i32_and(ops::i32_lt_u(ops::i32_add(l3, 1i32), l2), ops::i32_and(ops::i32_eq(s_i32_1, 1114628i32), ops::i32_eq(s_i32_2, 2228452i32))) != 0 {
            l3 = ops::i32_add(l3, 2i32);
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            'blk_21: {
                if ops::i32_and(ops::i32_lt_u(l3, l2), ops::i32_eq(s_i32_1, 1114625i32)) != 0 {
                    l3 = ops::i32_add(l3, 1i32);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l4 = s_i32_0;
    'blk_22: {
        'blk_23: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i32_0;
            'blk_24: {
                if ops::i32_ge_u(l3, l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l5 = s_i32_0;
            'blk_25: {
                if ops::i32_eq(l5, 1114423i32) != 0 {
                    l3 = ops::i32_add(l3, 1i32);
                    break 'blk_22;
                }
            }
            'blk_26: {
                if ops::i32_eq(l5, 1114625i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, ops::i32_add(l3, 1i32), host)?;
                    l3 = s_i32_0;
                }
            }
            'blk_27: {
                if ops::i32_ge_u(ops::i32_add(l3, 1i32), l2) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, ops::i32_add(l3, 1i32), host)?;
            'blk_28: {
                if ops::i32_or(ops::i32_ne(s_i32_0, 1114623i32), ops::i32_ne(s_i32_1, 2228452i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l0, ops::i32_add(l3, 2i32), host)?;
            'blk_29: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_30: {
                if ops::i32_ne(s_i32_0, 1114376i32) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l6 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
            l7 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            'blk_31: {
                if ops::i32_or(ops::i32_ge_u(l7, l2), ops::i32_ne(s_i32_1, 1114624i32)) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l6, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l10, 4i32), host)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_32: {
                'blk_33: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l10) != 0 {
                        break 'blk_32;
                    }
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l6, l9, host)?;
                    l11 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 6usize, l6, l9, host)?;
                    'blk_34: {
                        if ops::i32_and(ops::i64_eqz(s_i64_0), ops::i64_le_u(l11, 255i64)) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, ops::i32_wrap_i64(l11), host)?;
                        }
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_33;
                    break 'blk_33;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, l8, host)?;
            l3 = ops::i32_add(l7, 1i32);
            continue 'blk_23;
            break 'blk_23;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    'blk_35: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_36: {
        if ops::i32_or(ops::i32_ge_u(l3, l2), ops::i32_ne(s_i32_1, 1114624i32)) != 0 {
            return Ok(0i32);
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    vm.set_mapped_i32(g_map, 1usize, ops::i32_add(l3, 1i32))?;
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_1353e7fb6779(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l3, 2i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1116075i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114422i32, host)?;
            'blk_2: {
                if ops::i32_eqz(l3) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114374i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114387i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114375i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114387i32, host)?;
                }
            }
            l5 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l5, l4) != 0 {
                        break 'blk_3;
                    }
                    'blk_5: {
                        if ops::i32_gt_u(l5, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114424i32, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1116074i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l5, host)?;
                    l7 = s_i32_0;
                    l8 = 0i64;
                    'blk_6: {
                        if l1 != 0 {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
                            'blk_7: {
                                if ops::i32_lt_u(l5, s_i32_1) != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l1, l5, host)?;
                                    l8 = s_i64_0;
                                }
                            }
                        }
                    }
                    'blk_8: {
                        if ops::i32_and(ops::i32_eq(l2, 1i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                        } else {
                            'blk_9: {
                                if ops::i32_and(ops::i32_eq(l2, 2i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114372i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114374i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114376i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114375i32, host)?;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114373i32, host)?;
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l7, host)?;
                                }
                            }
                        }
                    }
                    l5 = ops::i32_add(l5, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114423i32, host)?;
            return Ok(l6);
        }
    }
    l9 = ops::i32_sub(l3, 2i32);
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114623i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228453i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114422i32, host)?;
    'blk_10: {
        if ops::i32_lt_u(l9, 2i32) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114628i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228452i32, host)?;
        }
    }
    'blk_11: {
        if ops::i32_eqz(l9) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114625i32, host)?;
        }
    }
    l5 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_12;
            }
            'blk_14: {
                if ops::i32_gt_u(l5, 0i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114625i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114623i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 2228452i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l5, host)?;
            l7 = s_i32_0;
            l8 = 0i64;
            'blk_15: {
                if l1 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
                    'blk_16: {
                        if ops::i32_lt_u(l5, s_i32_1) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l1, l5, host)?;
                            l8 = s_i64_0;
                        }
                    }
                }
            }
            'blk_17: {
                if ops::i32_and(ops::i32_eq(l2, 1i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                } else {
                    'blk_18: {
                        if ops::i32_and(ops::i32_eq(l2, 2i32), ops::i64_gt_u(l8, 0i64)) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114372i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114374i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114376i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114375i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l6, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114373i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l7, host)?;
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114624i32, host)?;
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114423i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, 1114624i32, host)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_d79158cc99c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    l2 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l2, l1) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l10, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(l9, 2i32), host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l8, l9) != 0 {
                        break 'blk_4;
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(s_i32_1, l8), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, s_i32_1, host)?;
                    l8 = ops::i32_add(l8, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
            l10 = s_i32_0;
            'blk_6: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l10, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, 5i32) != 0 {
                break 'blk_7;
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l13, host)?;
            'blk_9: {
                if ops::i32_and(ops::i32_eq(l14, 2i32), ops::i32_gt_u(s_i32_1, 0i32)) != 0 {
                    break 'blk_7;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l11, host)?;
            l16 = s_i32_0;
            l15 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l16) != 0 {
                        break 'blk_10;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, 1i32, l14, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
                    l10 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l10) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
                    l19 = s_i32_0;
                    l18 = 0i32;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l18, l19) != 0 {
                                break 'blk_13;
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                            l18 = ops::i32_add(l18, 1i32);
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l12, host)?;
            l16 = s_i32_0;
            l15 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l16) != 0 {
                        break 'blk_15;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, 2i32, l14, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
                    l10 = s_i32_0;
                    'blk_17: {
                        if ops::i32_eqz(l10) != 0 {
                            return Ok(0i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
                    l19 = s_i32_0;
                    l18 = 0i32;
                    'blk_18: {
                        'blk_19: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l18, l19) != 0 {
                                break 'blk_18;
                            }
                            s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                            s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                            l18 = ops::i32_add(l18, 1i32);
                            continue 'blk_19;
                            break 'blk_19;
                        }
                    }
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, 0i32, 0i32, l14, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
            l10 = s_i32_0;
            'blk_20: {
                if ops::i32_eqz(l10) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l10, host)?;
            l19 = s_i32_0;
            l18 = 0i32;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l19) != 0 {
                        break 'blk_21;
                    }
                    s_i64_1 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 11usize, l10, l18, host)?;
                    s_i64_2 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 12usize, l10, l18, host)?;
                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 13usize, l13, s_i64_1, s_i64_2, host)?;
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    return Ok(l13);
    }

}
