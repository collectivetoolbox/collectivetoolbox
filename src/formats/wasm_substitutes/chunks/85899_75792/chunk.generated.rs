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

//! Generated native Rust WebAssembly substitute chunk `85899_75792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_c17d652e6273(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    ops::i32_store(vm, 0, 8i32, 0u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_d3ef019e5b1c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_lt_u(l1, 29i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    l3 = ops::i32_add(l0, l1);
    l2 = l3;
    l1 = ops::i32_sub(l3, 8i32);
    ops::i32_store(vm, 0, 8i32, 0u32, l3)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_lt_u(l4, 128i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_lt_u(l4, 255i32) != 0 {
                    s_i32_0 = ops::i32_clz(ops::i32_shl(ops::i32_sub(255i32, l4), 24i32));
                } else {
                    s_i32_1 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
                    s_i32_0 = ops::i32_add(8i32, ops::i32_and(ops::i32_shr_u(s_i32_1, 2i32), 15i32));
                }
            }
        }
    }
    l5 = s_i32_0;
    l0 = ops::i32_add(l0, l5);
    'blk_4: {
        if ops::i32_gt_u(ops::i32_add(l0, 20i32), l1) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    'blk_5: {
        if ops::i32_ne(s_i32_0, -2105241356i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i32_ne(s_i32_0, -2071686924i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    'blk_7: {
        if ops::i32_ne(s_i32_0, -2038132492i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    'blk_8: {
        if ops::i32_ne(s_i32_0, -2004578060i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    'blk_9: {
        if ops::i32_ne(s_i32_0, -2021355276i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_10: {
        if ops::i32_ne(s_i32_0, -2054909708i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_11: {
        if ops::i32_ne(s_i32_0, -2088464140i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l0 = ops::i32_add(l0, 20i32);
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eq(l0, l1) != 0 {
                break 'blk_12;
            }
            'blk_14: {
                if ops::i32_gt_u(l0, l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            'blk_15: {
                if ops::i32_le_u(ops::i32_add(l0, 4i32), l1) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
                    'blk_16: {
                        if ops::i32_eq(s_i32_0, -2054909708i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
                    'blk_17: {
                        if ops::i32_eq(s_i32_0, -1081896716i32) != 0 {
                            l0 = ops::i32_add(l0, 4i32);
                            'blk_18: {
                                if ops::i32_ge_u(l0, l1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
            l4 = s_i32_0;
            'blk_19: {
                if ops::i32_lt_u(l4, 128i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_20: {
                        if ops::i32_lt_u(l4, 255i32) != 0 {
                            s_i32_0 = ops::i32_clz(ops::i32_shl(ops::i32_sub(255i32, l4), 24i32));
                        } else {
                            s_i32_1 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
                            s_i32_0 = ops::i32_add(8i32, ops::i32_and(ops::i32_shr_u(s_i32_1, 2i32), 15i32));
                        }
                    }
                }
            }
            l5 = s_i32_0;
            'blk_21: {
                if ops::i32_gt_u(ops::i32_add(l0, l5), l1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l0, 0u32)?;
            l6 = ops::i32_or(ops::i32_and(ops::i32_eq(l5, 1i32), ops::i32_eq(l4, 10i32)), ops::i32_and(ops::i32_eq(l5, 4i32), ops::i32_eq(s_i32_2, -1199468300i32)));
            'blk_22: {
                'blk_23: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(l5) != 0 {
                        break 'blk_22;
                    }
                    s_i32_1 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
                    ops::i32_store8(vm, 0, l2, 0u32, s_i32_1)?;
                    l0 = ops::i32_add(l0, 1i32);
                    l2 = ops::i32_add(l2, 1i32);
                    l5 = ops::i32_sub(l5, 1i32);
                    continue 'blk_23;
                    break 'blk_23;
                }
            }
            continue 'blk_13;
            break 'blk_13;
        }
    }
    'blk_24: {
        if ops::i32_eqz(l6) != 0 {
            ops::i32_store8(vm, 0, l2, 0u32, 10i32)?;
            l2 = ops::i32_add(l2, 1i32);
        }
    }
    ops::i32_store(vm, 0, 12i32, 0u32, ops::i32_sub(l2, l3))?;
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_d060530c03df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = ops::i32_add(l0, s_i32_1);
    l4 = l1;
    ops::i32_store(vm, 0, 8i32, 0u32, l4)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            ops::i32_store(vm, 0, 64i32, 0u32, 1i32)?;
            ops::i64_store(vm, 0, 68i32, 0u32, 1000000i64)?;
            ops::i64_store(vm, 0, 76i32, 0u32, 256i64)?;
            ops::i64_store(vm, 0, 84i32, 0u32, -1i64)?;
            ops::i64_store(vm, 0, 92i32, 0u32, 65536i64)?;
            ops::i64_store(vm, 0, 100i32, 0u32, -1i64)?;
            ops::i64_store(vm, 0, 108i32, 0u32, 4194304i64)?;
            ops::i64_store(vm, 0, 116i32, 0u32, 16777216i64)?;
            ops::i64_store(vm, 0, 124i32, 0u32, 1048576i64)?;
            ops::i64_store(vm, 0, 132i32, 0u32, 16777216i64)?;
        } else {
            l2 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eq(l0, l1) != 0 {
                        break 'blk_2;
                    }
                    'blk_4: {
                        if ops::i32_ge_u(l2, 76i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
                    l3 = s_i32_0;
                    'blk_5: {
                        if ops::i32_lt_u(l3, 128i32) != 0 {
                            l0 = ops::i32_add(l0, 1i32);
                        } else {
                            'blk_6: {
                                if ops::i32_gt_u(ops::i32_add(l0, 2i32), l1) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            'blk_7: {
                                if ops::i32_ne(ops::i32_and(l3, 254i32), 194i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_1 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
                            l3 = ops::i32_or(ops::i32_shl(ops::i32_and(l3, 3i32), 6i32), ops::i32_and(s_i32_1, 63i32));
                            l0 = ops::i32_add(l0, 2i32);
                        }
                    }
                    ops::i32_store8(vm, 0, l2, 64u32, l3)?;
                    l2 = ops::i32_add(l2, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            'blk_8: {
                if ops::i32_ne(l2, 76i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, 64i32, 0u32)?;
    'blk_9: {
        if ops::i32_ne(s_i32_0, 1i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, 68i32, 0u32)?;
    'blk_10: {
        if ops::i64_eqz(s_i64_0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, 76i32, 0u32)?;
    'blk_11: {
        if ops::i64_eqz(s_i64_0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l2 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eq(l2, 76i32) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 64u32)?;
            l3 = s_i32_0;
            'blk_14: {
                if ops::i32_lt_u(l3, 128i32) != 0 {
                    ops::i32_store8(vm, 0, l4, 0u32, l3)?;
                    l4 = ops::i32_add(l4, 1i32);
                } else {
                    ops::i32_store8(vm, 0, l4, 0u32, ops::i32_or(ops::i32_shr_u(l3, 6i32), 192i32))?;
                    ops::i32_store8(vm, 0, l4, 1u32, ops::i32_or(ops::i32_and(l3, 63i32), 128i32))?;
                    l4 = ops::i32_add(l4, 2i32);
                }
            }
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    ops::i32_store(vm, 0, 12i32, 0u32, ops::i32_sub(l4, l1))?;
    return Ok(0i32);
    }

}
