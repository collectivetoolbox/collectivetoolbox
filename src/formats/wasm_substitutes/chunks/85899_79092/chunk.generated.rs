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

//! Generated native Rust WebAssembly substitute chunk `85899_79092`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_a1c3053c557f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, l1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_u(l2, 128i32) != 0 {
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(1i32);
        }
    }
    'blk_3: {
        if ops::i32_lt_u(l2, 194i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 255i32) != 0 {
            'blk_5: {
                if ops::i32_gt_u(ops::i32_add(l0, 2i32), l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
            l3 = s_i32_0;
            'blk_6: {
                if ops::i32_ne(ops::i32_and(l3, 192i32), 128i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l5 = ops::i32_and(ops::i32_shr_u(l3, 2i32), 15i32);
            l6 = ops::i32_add(8i32, l5);
            'blk_7: {
                if ops::i32_gt_u(ops::i32_add(l0, l6), l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l7 = 2i32;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_8;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l7), 0u32)?;
                    l8 = s_i32_0;
                    'blk_10: {
                        if ops::i32_ne(ops::i32_and(l8, 192i32), 128i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
            l4 = s_i32_0;
            'blk_11: {
                if ops::i32_eqz(l5) != 0 {
                    'blk_12: {
                        if ops::i32_eqz(ops::i32_and(l3, 3i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                } else {
                    'blk_13: {
                        if ops::i32_and(ops::i32_eqz(ops::i32_and(l3, 3i32)), ops::i32_eqz(ops::i32_and(l4, 60i32))) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            vm.set_mapped_i32(g_map, 0usize, -1i32)?;
            return Ok(l6);
        }
    }
    'blk_14: {
        if ops::i32_eq(ops::i32_and(l2, 224i32), 192i32) != 0 {
            l6 = 2i32;
            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 31i32));
            l10 = 128i64;
        } else {
            'blk_15: {
                if ops::i32_eq(ops::i32_and(l2, 240i32), 224i32) != 0 {
                    l6 = 3i32;
                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 15i32));
                    l10 = 2048i64;
                } else {
                    'blk_16: {
                        if ops::i32_eq(ops::i32_and(l2, 248i32), 240i32) != 0 {
                            l6 = 4i32;
                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 7i32));
                            l10 = 65536i64;
                        } else {
                            'blk_17: {
                                if ops::i32_eq(ops::i32_and(l2, 252i32), 248i32) != 0 {
                                    l6 = 5i32;
                                    l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 3i32));
                                    l10 = 2097152i64;
                                } else {
                                    'blk_18: {
                                        if ops::i32_eq(ops::i32_and(l2, 254i32), 252i32) != 0 {
                                            l6 = 6i32;
                                            l9 = ops::i64_extend_i32_u(ops::i32_and(l2, 1i32));
                                            l10 = 67108864i64;
                                        } else {
                                            l6 = 7i32;
                                            l9 = 0i64;
                                            l10 = 2147483648i64;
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
    'blk_19: {
        if ops::i32_gt_u(ops::i32_add(l0, l6), l1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l7 = 1i32;
    'blk_20: {
        'blk_21: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_20;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l0, l7), 0u32)?;
            l8 = s_i32_0;
            'blk_22: {
                if ops::i32_ne(ops::i32_and(l8, 192i32), 128i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l9 = ops::i64_or(ops::i64_shl(l9, 6i64), ops::i64_extend_i32_u(ops::i32_and(l8, 63i32)));
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_21;
            break 'blk_21;
        }
    }
    'blk_23: {
        if ops::i64_lt_u(l9, l10) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_24: {
        if ops::i32_le_u(l6, 4i32) != 0 {
            vm.set_mapped_i32(g_map, 0usize, ops::i32_wrap_i64(l9))?;
        } else {
            vm.set_mapped_i32(g_map, 0usize, -1i32)?;
        }
    }
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_3893f6e17c06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = s_i32_0;
    l2 = ops::i32_add(l0, l1);
    l3 = ops::i32_and(ops::i32_add(l2, 7i32), -8i32);
    l4 = l3;
    l6 = ops::i32_add(l3, l1);
    s_i32_0 = vm.memory_size(0)?;
    l5 = ops::i32_shl(s_i32_0, 16i32);
    'blk_1: {
        if ops::i32_gt_u(l6, l5) != 0 {
            s_i32_0 = vm.memory_grow(0, ops::i32_shr_u(ops::i32_add(ops::i32_sub(l6, l5), 65535i32), 16i32), host)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, -1i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 1116720i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l7);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 1114370i32) != 0 {
            l8 = 1i32;
            l0 = ops::i32_add(l0, l7);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
            l7 = s_i32_0;
        } else {
            l8 = 0i32;
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_5: {
        if ops::i32_ne(s_i32_0, 1114372i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l7);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_6: {
        if ops::i32_ne(s_i32_0, 1114374i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, l7);
    l9 = 1i32;
    l10 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
            l7 = s_i32_0;
            l0 = ops::i32_add(l0, l7);
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
                    l7 = s_i32_0;
                    l0 = ops::i32_add(l0, l7);
                    l10 = ops::i32_add(l10, 1i32);
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 1114374i32) != 0 {
                            l9 = ops::i32_add(l9, 1i32);
                            l10 = ops::i32_add(l10, 1i32);
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, 1114375i32) != 0 {
                                    l9 = ops::i32_sub(l9, 1i32);
                                    if ops::i32_eqz(l9) != 0 {
                                        break 'blk_7;
                                    }
                                } else {
                                    l10 = ops::i32_add(l10, 1i32);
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
    'blk_12: {
        if ops::i32_eqz(l10) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            if ops::i32_eq(s_i32_0, 1114373i32) != 0 {
                break 'blk_13;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, 1114367i32) != 0 {
                    l0 = ops::i32_add(l0, l7);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
                    l7 = s_i32_0;
                    vm.memory_copy(0, 0, l4, l0, l7, host)?;
                    l0 = ops::i32_add(l0, l7);
                    l4 = ops::i32_add(l4, l7);
                } else {
                    vm.memory_copy(0, 0, l4, l0, l7, host)?;
                    l0 = ops::i32_add(l0, l7);
                    l4 = ops::i32_add(l4, l7);
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    l0 = ops::i32_add(l0, l7);
    'blk_16: {
        if ops::i32_ne(l8, 0i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, l0, l2, host)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            'blk_17: {
                if ops::i32_ne(s_i32_0, 1114371i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l0 = ops::i32_add(l0, l7);
        }
    }
    'blk_18: {
        if ops::i32_ne(l0, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    'blk_19: {
        if ops::i32_eq(l4, l3) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    ops::i32_store(vm, 0, 8i32, 0u32, l3)?;
    ops::i32_store(vm, 0, 12i32, 0u32, ops::i32_sub(l4, l3))?;
    return Ok(0i32);
    }

}
