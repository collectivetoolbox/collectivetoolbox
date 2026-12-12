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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_7`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_3928a3ae449e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 1114112i64, ops::i64_extend_i32_u(l0), host)?;
    l2 = s_i64_0;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_9389bb02341d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 2228224i64, ops::i64_extend_i32_u(l0), host)?;
    l2 = s_i64_0;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_dee4d2c2a7f3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = 517i32;
        } else {
            s_i32_0 = 518i32;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_dee4d2c2a7f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_dee4d2c2a7f3_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3eeee9cae650(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            'blk_2: {
                if ops::i64_ge_u(s_i64_0, 1114112i64) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, 2228223i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_37e9724b6bc6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1114112i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_af6e6b4be306(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            'blk_2: {
                if ops::i64_ge_u(s_i64_0, 2228224i64) != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, 3342335i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_755fd49ff3f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 2228224i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_ca43eec73f7b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            'blk_2: {
                if ops::i64_le_u(l2, 127i64) != 0 {
                    s_i64_0 = 1i64;
                } else {
                    'blk_3: {
                        if ops::i64_le_u(l2, 2047i64) != 0 {
                            s_i64_0 = 2i64;
                        } else {
                            'blk_4: {
                                if ops::i64_le_u(l2, 65535i64) != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    'blk_5: {
                                        if ops::i64_le_u(l2, 2097151i64) != 0 {
                                            s_i64_0 = 4i64;
                                        } else {
                                            'blk_6: {
                                                if ops::i64_le_u(l2, 67108863i64) != 0 {
                                                    s_i64_0 = 5i64;
                                                } else {
                                                    'blk_7: {
                                                        if ops::i64_le_u(l2, 2147483647i64) != 0 {
                                                            s_i64_0 = 6i64;
                                                        } else {
                                                            'blk_8: {
                                                                if ops::i64_le_u(l2, 68719476735i64) != 0 {
                                                                    s_i64_0 = 7i64;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                                    l4 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 128i32, l4, host)?;
                                                                    l5 = s_i32_0;
                                                                    'blk_9: {
                                                                        if ops::i32_le_u(l5, 38i32) != 0 {
                                                                            s_i32_0 = 0i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 38i32, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 5i32, host)?;
                                                                            s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
                                                                        }
                                                                    }
                                                                    l6 = s_i32_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l6), host)?;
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
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 128i32, l7, host)?;
            l8 = s_i32_0;
            'blk_10: {
                if ops::i32_le_u(l8, 38i32) != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, 38i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 5i32, host)?;
                    s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
                }
            }
            l9 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l9), host)?;
        }
    }
    l10 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_9ebdc246b26f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l4, 0i64) != 0 {
            s_i32_0 = ops::i64_le_u(l3, 127i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(());
        } else {
        }
    }
    'blk_3: {
        if ops::i64_eq(l4, 0i64) != 0 {
            s_i32_0 = ops::i64_le_u(l3, 68719476735i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            l6 = 192i32;
            'blk_5: {
                if ops::i64_le_u(l3, 2047i64) != 0 {
                } else {
                    'blk_6: {
                        if ops::i64_le_u(l3, 65535i64) != 0 {
                            l5 = 2i32;
                            l6 = 224i32;
                        } else {
                            'blk_7: {
                                if ops::i64_le_u(l3, 2097151i64) != 0 {
                                    l5 = 3i32;
                                    l6 = 240i32;
                                } else {
                                    'blk_8: {
                                        if ops::i64_le_u(l3, 67108863i64) != 0 {
                                            l5 = 4i32;
                                            l6 = 248i32;
                                        } else {
                                            'blk_9: {
                                                if ops::i64_le_u(l3, 2147483647i64) != 0 {
                                                    l5 = 5i32;
                                                    l6 = 252i32;
                                                } else {
                                                    l5 = 6i32;
                                                    l6 = 254i32;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 6i32, host)?;
            l7 = s_i32_0;
            s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l3, l7, host)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(l6, s_i32_2), 255i32), host)?;
            l8 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_lt_u(l8, l5)) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, 1i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l8, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 6i32, host)?;
                    l9 = s_i32_0;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l3, l9, host)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_2, 63i64), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, 1i32, host)?;
                    l8 = s_i32_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, 128i32, l11, host)?;
    l12 = s_i32_0;
    'blk_12: {
        if ops::i32_le_u(l12, 38i32) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, 38i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 5i32, host)?;
            s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l13, 6i32, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, 6i32, host)?;
    l15 = s_i32_0;
    'blk_13: {
        if ops::i32_lt_u(l15, 128i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l15, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_0, 3i64), host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l16 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 255i32, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l13, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, 2i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, ops::i32_and(ops::i32_or(s_i32_2, l16), 255i32)), 255i32), host)?;
    l17 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_lt_u(l17, l14)) != 0 {
                break 'blk_14;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, 1i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l17, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 6i32, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, l18, host)?;
            l19 = s_i32_0;
            s_i64_2 = ops::i64_load(vm, 0, l19, 0u32)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_2, 63i64), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, 1i32, host)?;
            l17 = s_i32_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_acffd3f931d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_04c09b9e4e8d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 4i64), 64i64), host)?;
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
                l8 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
                l9 = s_i64_0;
                'blk_4: {
                    if ops::i64_eq(l9, 0i64) != 0 {
                        'blk_5: {
                            if ops::i64_le_u(l8, 127i64) != 0 {
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l8, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
                            } else {
                                'blk_6: {
                                    if ops::i64_ge_u(l8, 65536i64) != 0 {
                                        s_i32_0 = ops::i64_le_u(l8, 2097151i64);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_7: {
                                    if s_i32_0 != 0 {
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 18i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(240i32, s_i32_2), 255i32), host)?;
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 12i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 6i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(l8, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                    } else {
                                        'blk_8: {
                                            if ops::i64_ge_u(l8, 2097152i64) != 0 {
                                                s_i32_0 = ops::i64_le_u(l8, 67108863i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 24i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(248i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 18i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 12i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l8, 6i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(l8, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l7, host)?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, l7, host)?;
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_7670c2866977(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, 128i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(ops::i32_and(l9, 255i32)), 0i64, host)?;
            l11 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, 194i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l16 = s_i32_0;
            l17 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, 255i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            'blk_5: {
                if ops::i64_ge_u(s_i64_0, l3) != 0 {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l21 = s_i32_0;
                    l22 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l24);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l25, 192i32), 255i32), 128i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l27 = s_i32_0;
                    l28 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l30);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, 2i32, host)?;
            l31 = ops::i32_and(ops::i32_and(ops::i32_and(s_i32_0, 15i32), 255i32), 255i32);
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l31), host)?;
            l32 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l32, host)?;
            'blk_7: {
                if ops::i64_gt_u(s_i64_0, l3) != 0 {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l34 = s_i32_0;
                    l35 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                    ops::i32_store(vm, 0, l36, 4u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l25, 3i32), 255i32), 255i32)), host)?;
            l38 = s_i32_0;
            l39 = 2i64;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l39, l32)) != 0 {
                        break 'blk_8;
                    }
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l39, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l40, 192i32), 255i32), 128i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                            l42 = s_i32_0;
                            l43 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store(vm, 0, l44, 4u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            l45 = l44;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l38, 6i32, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l40, 63i32), 255i32), 255i32)), host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                    l38 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l39, 1i64, host)?;
                    l39 = s_i64_0;
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            'blk_11: {
                if ops::i32_eq(l31, 0i32) != 0 {
                    s_i32_0 = 36i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, 6i32, l31, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, 32i32, s_i32_1, host)?;
                }
            }
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l46, host)?;
            vm.deduct_1(host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l38, l47, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l49 = s_i32_0;
                    l50 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l52);
                } else {
                }
            }
            l53 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l38, host)?;
            l54 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l32, host)?;
            l55 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l53)?;
            ops::i32_store(vm, 0, l56, 4u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l57);
        } else {
        }
    }
    l58 = 7i64;
    l59 = 2147483648i64;
    l60 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l9, 224i32), 255i32), 192i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l58 = 2i64;
            l59 = 128i64;
            l60 = 31i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l9, 240i32), 255i32), 224i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l58 = 3i64;
                    l59 = 2048i64;
                    l60 = 15i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l9, 248i32), 255i32), 240i32, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l58 = 4i64;
                            l59 = 65536i64;
                            l60 = 7i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l9, 252i32), 255i32), 248i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l58 = 5i64;
                                    l59 = 2097152i64;
                                    l60 = 3i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l9, 254i32), 255i32), 252i32, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l58 = 6i64;
                                            l59 = 67108864i64;
                                            l60 = 1i32;
                                        } else {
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
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l58, host)?;
    'blk_18: {
        if ops::i64_gt_u(s_i64_0, l3) != 0 {
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l62 = s_i32_0;
            l63 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l61)?;
            ops::i32_store(vm, 0, l64, 4u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            l65 = l64;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l65);
        } else {
        }
    }
    l66 = ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l9, l60), 255i32), 255i32));
    l67 = 1i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l67, l58)) != 0 {
                break 'blk_19;
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l67, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l68, 192i32), 255i32), 128i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l70 = s_i32_0;
                    l71 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l69)?;
                    ops::i32_store(vm, 0, l72, 4u32, l70)?;
                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l73);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l66, 6i32, host)?;
            l66 = ops::i64_or(s_i64_0, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l68, 63i32), 255i32), 255i32)));
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l67, 1i64, host)?;
            l67 = s_i64_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    'blk_22: {
        if ops::i64_lt_u(l66, l59) != 0 {
            l74 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l75 = s_i32_0;
            l76 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store8(vm, 0, l77, 0u32, l74)?;
            ops::i32_store(vm, 0, l77, 4u32, l75)?;
            ops::i64_store(vm, 0, l77, 8u32, l76)?;
            l78 = l77;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l78);
        } else {
        }
    }
    l79 = 1i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l66, 0i64, host)?;
    l80 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l58, host)?;
    l81 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i32_store8(vm, 0, l82, 0u32, l79)?;
    ops::i32_store(vm, 0, l82, 4u32, l80)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    l83 = l82;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l83);
    }

    #[inline(never)]
    pub fn f_e0dbb4c25749(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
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
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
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
    let mut l65: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l2, 2i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 128i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l6 = ops::i64_extend_i32_u(ops::i32_and(l5, 255i32));
                    l7 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l8 = s_i32_1;
                    ops::i64_store(vm, 0, l8, 0u32, l6)?;
                    ops::i64_store(vm, 0, l8, 8u32, l7)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l8, host)?;
                    l4 = ops::i64_add(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, 240i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, 247i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l9 = ops::i64_add(l4, 4i64);
                    'blk_6: {
                        if ops::i64_gt_u(l9, l2) != 0 {
                            l10 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            l12 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                            ops::i32_store(vm, 0, l13, 4u32, l12)?;
                            l14 = l13;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l14);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 2i64), host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 3i64), host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l15, 192i32), 255i32), 128i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l16, 192i32), 255i32), 128i32, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l17, 192i32), 255i32), 128i32, host)?;
                                }
                            }
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l18 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            l22 = l21;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l22);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l5, 7i32), 255i32), 255i32)), 18i32, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l15, 63i32), 255i32), 255i32)), 12i32, host)?;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l16, 63i32), 255i32), 255i32)), 6i32, host)?;
                    l23 = ops::i64_or(s_i64_0, ops::i64_or(s_i64_1, ops::i64_or(s_i64_2, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l17, 63i32), 255i32), 255i32)))));
                    'blk_10: {
                        if ops::i64_lt_u(l23, 65536i64) != 0 {
                            l24 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                            l26 = l25;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
                            ops::i32_store(vm, 0, l27, 4u32, l26)?;
                            l28 = l27;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l28);
                        } else {
                        }
                    }
                    l29 = l23;
                    l30 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l31 = s_i32_1;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l31, host)?;
                    l4 = l9;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l5, 248i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, 251i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l32 = ops::i64_add(l4, 5i64);
                    'blk_13: {
                        if ops::i64_gt_u(l32, l2) != 0 {
                            l33 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                            l35 = l34;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                            ops::i32_store(vm, 0, l36, 4u32, l35)?;
                            l37 = l36;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l37);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 2i64), host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 3i64), host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l4, 4i64), host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l38, 192i32), 255i32), 128i32, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l39, 192i32), 255i32), 128i32, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l40, 192i32), 255i32), 128i32, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l41, 192i32), 255i32), 128i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l42 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store8(vm, 0, l45, 0u32, l42)?;
                            ops::i32_store(vm, 0, l45, 4u32, l44)?;
                            l46 = l45;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l46);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l5, 3i32), 255i32), 255i32)), 24i32, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l38, 63i32), 255i32), 255i32)), 18i32, host)?;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l39, 63i32), 255i32), 255i32)), 12i32, host)?;
                    s_i64_3 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l40, 63i32), 255i32), 255i32)), 6i32, host)?;
                    l47 = ops::i64_or(s_i64_0, ops::i64_or(s_i64_1, ops::i64_or(s_i64_2, ops::i64_or(s_i64_3, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l41, 63i32), 255i32), 255i32))))));
                    'blk_18: {
                        if ops::i64_lt_u(l47, 2097152i64) != 0 {
                            l48 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    l53 = l47;
                    l54 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l55 = s_i32_1;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l55, host)?;
                    l4 = l32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l57)?;
                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                    l61 = l60;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l61);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l56, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l62 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l63 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l64 = s_i32_0;
    ops::i32_store8(vm, 0, l64, 0u32, l62)?;
    ops::i32_store(vm, 0, l64, 4u32, l63)?;
    l65 = l64;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l65);
    }

    #[inline(never)]
    pub fn f_30ccbe40b7ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 203i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l2, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l2, 616i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l2, 2239i32);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 255i32, host)?;
            l3 = s_i32_0;
            l4 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l3)?;
            ops::i32_store(vm, 0, l5, 20u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 16u32, l6)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_afc5de0ae2c0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    'blk_1: {
        if l0 != 0 {
            l3 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 316i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_afc5de0ae2c0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_afc5de0ae2c0_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_07f028410d83(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 270i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(s_i32_0, 255i32), host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l6, 271i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_5: {
                                if ops::i64_eq(l4, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l6, 262i32);
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 255i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l5, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 271i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_96919e74217b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), 5i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 260i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 262i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 263i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    l4 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                l9 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l9, 261i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_5: {
                            if ops::i32_eq(l9, 255i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l9, 2239i32);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 255i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l8, host)?;
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 261i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_b819b47200f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 6i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 127i32, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 7i32, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l4)?;
            ops::i32_store(vm, 0, l8, 20u32, l5)?;
            ops::i32_store(vm, 0, l8, 24u32, l6)?;
            ops::i32_store(vm, 0, l8, 28u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 26i64, host)?;
    l10 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 6i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 11i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 22i64, host)?;
    l11 = s_i32_0;
    l12 = l2;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l12, s_i32_1, host)?;
            if ops::i32_eqz(ops::i32_eqz(s_i32_0)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = ops::i64_load(vm, 0, l12, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_and(s_i64_0, 63i64), host)?;
            l13 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, 127i32, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l11, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l12, 6i32, host)?;
            l12 = s_i32_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l14 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l14, 0i64)) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l14, 1i64, host)?;
            l14 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l11, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 7i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_c70e885f7826_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 199i32;
    l3 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l3;
    let __t2 = l4;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_c70e885f7826(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c70e885f7826_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_102946209b82_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_102946209b82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_102946209b82_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1f267af7a814(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l2, 2i64, host)?;
    s_i64_1 = ops::i64_div_u(s_i64_1, 3i64)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 10i64, s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l3 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 203i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 3i64, host)?;
            if ops::i32_eqz(ops::i64_le_u(s_i64_0, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l6 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l7 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, 2i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l5, 3i32), 255i32), 4i32, host)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l6, 4i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l6, 15i32), 255i32), 2i32, host)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l7, 6i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_and(l7, 63i32), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 3i64, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l2, l4, host)?;
    l8 = s_i64_0;
    'blk_3: {
        if ops::i64_eq(l8, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
            l9 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, 2i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l9, 3i32), 255i32), 4i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
        } else {
            'blk_4: {
                if ops::i64_eq(l8, 2i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                    l10 = s_i32_0;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l4, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                    l11 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, 2i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l10, 3i32), 255i32), 4i32, host)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l11, 4i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l11, 15i32), 255i32), 2i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                } else {
                }
            }
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 204i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l3, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_53f314924573(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l2, 247i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l2, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l2, 250i32);
                        }
                    }
                }
            }
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_07978c2d51c1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l5 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l5, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l5, 247i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            s_i32_0 = 251i32;
        }
    }
    l6 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l7 = s_i64_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l3)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_6: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 2i64, host)?;
                    l7 = s_i64_0;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l8, l6) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                            l9 = s_i64_0;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l9);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
                            l7 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l10 = l3;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_50f50d9023b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l4, l3) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l4, host)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l5 = l4;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_c8b50638867e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l5 = s_i32_0;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
    l10 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l10, 2239i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l11 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l11, l3) != 0 {
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l13 = s_i32_0;
                    l14 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l12)?;
                    ops::i32_store(vm, 0, l15, 4u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l16);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l11, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    'blk_5: {
                        if ops::i64_ge_u(s_i64_0, l3) != 0 {
                            l18 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                            l19 = s_i32_0;
                            l20 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                            ops::i32_store(vm, 0, l21, 4u32, l19)?;
                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                            l22 = l21;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l22);
                        } else {
                            l23 = 1i32;
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                            l24 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 3i64, host)?;
                            l25 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store8(vm, 0, l26, 0u32, l23)?;
                            ops::i32_store(vm, 0, l26, 4u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            l27 = l26;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l27);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                    l28 = 1i32;
                    l29 = l17;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l30 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l10, 255i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            'blk_7: {
                if ops::i64_ge_u(s_i64_0, l3) != 0 {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l34 = s_i32_0;
                    l35 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                    ops::i32_store(vm, 0, l36, 4u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    s_i32_0 = l36;
                } else {
                    l37 = 1i32;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l38 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l39 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l37)?;
                    ops::i32_store(vm, 0, l40, 4u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = l40;
                }
            }
        } else {
            l41 = 1i32;
            l42 = l9;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l43 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
            ops::i32_store(vm, 0, l44, 4u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = l44;
        }
    }
    l45 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_0a19fc28bed2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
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
    let mut l29: i64 = 0i64;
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
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
    l11 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l3)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l12, host)?;
            l13 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l13, 271i32) != 0 {
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                    l15 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    l16 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l18);
                } else {
                }
            }
            l19 = l12;
            'blk_6: {
                if ops::i32_eq(l13, 2239i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    'blk_7: {
                        if ops::i64_ge_u(s_i64_0, l3) != 0 {
                            l20 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                            l22 = l21;
                            l23 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l20)?;
                            ops::i32_store(vm, 0, l24, 4u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            l25 = l24;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l25);
                        } else {
                        }
                    }
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l19, host)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 2i64, host)?;
                            'blk_9: {
                                if ops::i64_ge_u(s_i64_0, l3) != 0 {
                                    l26 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l27 = s_i32_0;
                                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                    l28 = l27;
                                    l29 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l30 = s_i32_0;
                                    ops::i32_store8(vm, 0, l30, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l30, 4u32, l28)?;
                                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                                    l31 = l30;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l31);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 2i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l19 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 3i64, host)?;
                            l11 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 2i64, host)?;
                            l11 = s_i64_0;
                        }
                    }
                } else {
                    'blk_10: {
                        if ops::i32_eq(l13, 255i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                            'blk_11: {
                                if ops::i64_ge_u(s_i64_0, l3) != 0 {
                                    l32 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l33 = s_i32_0;
                                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                    l34 = l33;
                                    l35 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l36 = s_i32_0;
                                    ops::i32_store8(vm, 0, l36, 0u32, l32)?;
                                    ops::i32_store(vm, 0, l36, 4u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    l37 = l36;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l37);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l19 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 2i64, host)?;
                            l11 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, 1i64, host)?;
                            l11 = s_i64_0;
                        }
                    }
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l19, 0u32)?;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, 127i64);
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    l41 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l38)?;
                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l43);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l19, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l44 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    l47 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store8(vm, 0, l48, 0u32, l44)?;
    ops::i32_store(vm, 0, l48, 4u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    l49 = l48;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l49);
    }

    #[inline(never)]
    pub fn f_ecc15cf6dafc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 5i64, host)?;
    'blk_1: {
        if ops::i64_gt_u(s_i64_0, l3) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l5)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i64_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            'blk_3: {
                if ops::i32_ne(s_i32_0, 262i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 3i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 263i32);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            l15 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l11)?;
            ops::i32_store(vm, 0, l16, 4u32, l12)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i64_store(vm, 0, l16, 16u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l1, 2i64), host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_sub(l3, l1), host)?;
    l19 = s_i32_0;
    l20 = ops::i64_add(l1, 4i64);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l20, l3)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l21, host)?;
            l22 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l22, 261i32) != 0 {
                    l23 = 1i32;
                    l24 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                    l25 = s_i32_0;
                    l26 = ops::i64_add(l20, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l23)?;
                    ops::i32_store(vm, 0, l27, 4u32, l24)?;
                    ops::i32_store(vm, 0, l27, 8u32, l25)?;
                    ops::i64_store(vm, 0, l27, 16u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l28);
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l22, 2239i32) != 0 {
                    l29 = ops::i64_add(l20, 1i64);
                    'blk_9: {
                        if ops::i64_ge_u(l29, l3) != 0 {
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                            l33 = l32;
                            l34 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l30)?;
                            ops::i32_store(vm, 0, l35, 4u32, l31)?;
                            ops::i32_store(vm, 0, l35, 8u32, l33)?;
                            ops::i64_store(vm, 0, l35, 16u32, l34)?;
                            l36 = l35;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l36);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l29, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l37, host)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l38 = ops::i64_add(l20, 2i64);
                            'blk_11: {
                                if ops::i64_ge_u(l38, l3) != 0 {
                                    l39 = 0i32;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                                    l42 = l41;
                                    l43 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store8(vm, 0, l44, 0u32, l39)?;
                                    ops::i32_store(vm, 0, l44, 4u32, l40)?;
                                    ops::i32_store(vm, 0, l44, 8u32, l42)?;
                                    ops::i64_store(vm, 0, l44, 16u32, l43)?;
                                    l45 = l44;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l45);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l38, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                            l20 = ops::i64_add(l20, 3i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, l37, host)?;
                            l20 = ops::i64_add(l20, 2i64);
                        }
                    }
                } else {
                    'blk_12: {
                        if ops::i32_eq(l22, 255i32) != 0 {
                            l46 = ops::i64_add(l20, 1i64);
                            'blk_13: {
                                if ops::i64_ge_u(l46, l3) != 0 {
                                    l47 = 0i32;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                                    l48 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l49 = s_i32_0;
                                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                                    l50 = l49;
                                    l51 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                    l52 = s_i32_0;
                                    ops::i32_store8(vm, 0, l52, 0u32, l47)?;
                                    ops::i32_store(vm, 0, l52, 4u32, l48)?;
                                    ops::i32_store(vm, 0, l52, 8u32, l50)?;
                                    ops::i64_store(vm, 0, l52, 16u32, l51)?;
                                    l53 = l52;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l53);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l46, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, s_i32_1, host)?;
                            l20 = ops::i64_add(l20, 2i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l19, l21, host)?;
                            l20 = ops::i64_add(l20, 1i64);
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l54 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    l55 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    l57 = l56;
    l58 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l59 = s_i32_0;
    ops::i32_store8(vm, 0, l59, 0u32, l54)?;
    ops::i32_store(vm, 0, l59, 4u32, l55)?;
    ops::i32_store(vm, 0, l59, 8u32, l57)?;
    ops::i64_store(vm, 0, l59, 16u32, l58)?;
    l60 = l59;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l60);
    }

    #[inline(never)]
    pub fn f_07dac6429a40(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l26: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 4i64, host)?;
    'blk_1: {
        if ops::i64_gt_u(s_i64_0, l3) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l4)?;
            ops::i32_store(vm, 0, l10, 4u32, l5)?;
            ops::i32_store8(vm, 0, l10, 8u32, l6)?;
            ops::i32_store(vm, 0, l10, 12u32, l8)?;
            ops::i64_store(vm, 0, l10, 16u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 6i32) != 0 {
            l12 = 0i32;
            l13 = 0i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l12)?;
            ops::i32_store(vm, 0, l18, 4u32, l13)?;
            ops::i32_store8(vm, 0, l18, 8u32, l14)?;
            ops::i32_store(vm, 0, l18, 12u32, l16)?;
            ops::i64_store(vm, 0, l18, 16u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l19);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 0i32;
            l22 = 0i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l21)?;
            ops::i32_store(vm, 0, l27, 4u32, l22)?;
            ops::i32_store8(vm, 0, l27, 8u32, l23)?;
            ops::i32_store(vm, 0, l27, 12u32, l25)?;
            ops::i64_store(vm, 0, l27, 16u32, l26)?;
            l28 = l27;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l28);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
    l29 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 2i64, host)?;
    l30 = s_i64_0;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l30, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 11i32) != 0 {
            l31 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l30, 1i64, host)?;
            l30 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 22i64, host)?;
    l32 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l30, l3)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l30, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l33 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l33, 7i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    'blk_8: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l34 = 0i32;
                            l35 = 0i32;
                            l36 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                            l38 = l37;
                            l39 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l34)?;
                            ops::i32_store(vm, 0, l40, 4u32, l35)?;
                            ops::i32_store8(vm, 0, l40, 8u32, l36)?;
                            ops::i32_store(vm, 0, l40, 12u32, l38)?;
                            ops::i64_store(vm, 0, l40, 16u32, l39)?;
                            l41 = l40;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l41);
                        } else {
                            l42 = 1i32;
                            l43 = l29;
                            l44 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l32, host)?;
                            l45 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l30, 1i64, host)?;
                            l46 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l42)?;
                            ops::i32_store(vm, 0, l47, 4u32, l43)?;
                            ops::i32_store8(vm, 0, l47, 8u32, l44)?;
                            ops::i32_store(vm, 0, l47, 12u32, l45)?;
                            ops::i64_store(vm, 0, l47, 16u32, l46)?;
                            l48 = l47;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l48);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            'blk_9: {
                if ops::i32_lt_u(l33, 127i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_gt_u(l33, 190i32);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l49 = 0i32;
                    l50 = 0i32;
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    l54 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store8(vm, 0, l55, 0u32, l49)?;
                    ops::i32_store(vm, 0, l55, 4u32, l50)?;
                    ops::i32_store8(vm, 0, l55, 8u32, l51)?;
                    ops::i32_store(vm, 0, l55, 12u32, l53)?;
                    ops::i64_store(vm, 0, l55, 16u32, l54)?;
                    l56 = l55;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l56);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l33, 127i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l32, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l30, 1i64, host)?;
            l30 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l57 = 0i32;
    l58 = 0i32;
    l59 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    l61 = l60;
    l62 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l63 = s_i32_0;
    ops::i32_store8(vm, 0, l63, 0u32, l57)?;
    ops::i32_store(vm, 0, l63, 4u32, l58)?;
    ops::i32_store8(vm, 0, l63, 8u32, l59)?;
    ops::i32_store(vm, 0, l63, 12u32, l61)?;
    ops::i64_store(vm, 0, l63, 16u32, l62)?;
    l64 = l63;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_b7d80c9b5096(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, -1i64, 288230376151711743i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 1i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l9 = 0i32;
                        s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                        l10 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l11 = s_i32_0;
                        ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                        ops::i32_store(vm, 0, l11, 4u32, l10)?;
                        l12 = l11;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l12);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 6i32, host)?;
                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(ops::i32_and(l8, 255i32)), host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                l3 = s_i32_0;
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 1i32;
    l14 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l15 = s_i32_0;
    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
    ops::i32_store(vm, 0, l15, 4u32, l14)?;
    l16 = l15;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_4681c8b92e26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 203i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, 199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 8u32)?;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l11)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, 0i64);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l24 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l24, host)?;
    l25 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
    l26 = s_i64_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l26, l3)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_10: {
                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    'blk_11: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), l24) != 0 {
                            l27 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l25, host)?;
                            l28 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 1i64, host)?;
                            l29 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store8(vm, 0, l30, 0u32, l27)?;
                            ops::i32_store(vm, 0, l30, 4u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l31);
                        } else {
                            l32 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            l35 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store8(vm, 0, l36, 0u32, l32)?;
                            ops::i32_store(vm, 0, l36, 4u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l37);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 4i64, host)?;
            'blk_12: {
                if ops::i64_gt_u(s_i64_0, l3) != 0 {
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    l41 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l38)?;
                    ops::i32_store(vm, 0, l42, 4u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l43);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l26, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l46 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 3i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l47 = s_i32_0;
            'blk_13: {
                if ops::i32_lt_u(l44, 127i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_14: {
                        if ops::i32_gt_u(l44, 190i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_15: {
                                if ops::i32_lt_u(l45, 127i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_gt_u(l45, 190i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    l51 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store8(vm, 0, l52, 0u32, l48)?;
                    ops::i32_store(vm, 0, l52, 4u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l53);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l44, 127i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l54 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l45, 127i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l55 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l54, 2i32, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l55, 4i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l25, ops::i32_and(ops::i32_or(s_i32_1, s_i32_2), 255i32), host)?;
            'blk_17: {
                if ops::i32_eq(l46, 195i32) != 0 {
                    'blk_18: {
                        if ops::i32_ne(l47, 195i32) != 0 {
                            l56 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                            l58 = l57;
                            l59 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l60 = s_i32_0;
                            ops::i32_store8(vm, 0, l60, 0u32, l56)?;
                            ops::i32_store(vm, 0, l60, 4u32, l58)?;
                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                            l61 = l60;
                            vm.deduct_1(host)?;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l61);
                        } else {
                        }
                    }
                } else {
                    'blk_19: {
                        if ops::i32_lt_u(l46, 127i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_gt_u(l46, 190i32);
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l62 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            l64 = l63;
                            l65 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store8(vm, 0, l66, 0u32, l62)?;
                            ops::i32_store(vm, 0, l66, 4u32, l64)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l66, 8u32, l65)?;
                            l67 = l66;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l67);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l46, 127i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l68 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l55, 15i32), 255i32), 4i32, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l68, 2i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l25, ops::i32_and(ops::i32_or(s_i32_1, s_i32_2), 255i32), host)?;
                    'blk_21: {
                        if ops::i32_ne(l47, 195i32) != 0 {
                            'blk_22: {
                                if ops::i32_lt_u(l47, 127i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_gt_u(l47, 190i32);
                                }
                            }
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    l69 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                    l71 = l70;
                                    l72 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l69)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l71)?;
                                    ops::i64_store(vm, 0, l73, 8u32, l72)?;
                                    l74 = l73;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l74);
                                } else {
                                }
                            }
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l47, 127i32, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l75 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l68, 3i32), 255i32), 6i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l25, ops::i32_and(ops::i32_or(s_i32_1, l75), 255i32), host)?;
                        } else {
                        }
                    }
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l26, 4i64, host)?;
            l26 = s_i64_0;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l76 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    l79 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store8(vm, 0, l80, 0u32, l76)?;
    ops::i32_store(vm, 0, l80, 4u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_8339532bc289(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 128i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 1i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 194i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 0i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 224i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = 2i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 240i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l8 = 3i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 248i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l9 = 4i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 252i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l10 = 5i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 254i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l11 = 6i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 254i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l12 = 7i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = ops::i64_add(l1, 1i64);
    'blk_9: {
        if ops::i64_ge_u(l13, l2) != 0 {
            l14 = 0i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l13, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_and(l15, 192i32), 255i32), 128i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l16 = 0i64;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, 2i32, host)?;
    l17 = ops::i64_add(8i64, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(s_i32_1, 15i32), 255i32), 255i32)));
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_e3398a772713(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 20i64) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l2, 4i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, 16i64, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 132i32)?;
    ops::i32_store8(vm, 0, l9, 20u32, 244i32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l10 = s_i32_2;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 144i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 132i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 134i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 244i32)?;
    ops::i32_store8(vm, 0, l10, 20u32, 144i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l11 = s_i32_2;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 132i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 136i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 244i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l11, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l12 = s_i32_2;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 144i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 132i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 135i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, l12, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l8, l2, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 132i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 133i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_sub(l8, 16i64), host)?;
    vm.deduct_1(host)?;
    l19 = s_i32_0;
    l20 = 16i64;
    l21 = 0i32;
    l22 = 16i64;
    'blk_4: {
        if ops::i64_ge_u(l8, 5i64) != 0 {
            s_i64_0 = ops::i64_sub(l8, 5i64);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l23 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, l23)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l22, host)?;
            l24 = ops::i32_and(s_i32_0, 255i32);
            'blk_7: {
                if ops::i32_eq(l24, 244i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 2i64), host)?;
                    l25 = ops::i32_and(s_i32_0, 255i32);
                    'blk_8: {
                        if ops::i32_le_u(ops::i32_sub(l25, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 1i64), host)?;
                            'blk_9: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 3i64), host)?;
                                    l26 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_10: {
                                        if ops::i32_eq(l25, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l26, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l21 = 1i32;
                                            'blk_12: {
                                                if ops::i64_gt_u(l22, l20) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l20, l22, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l19, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l22 = ops::i64_add(l22, 4i64);
                                            l20 = l22;
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l22, l8, host)?;
                                            l27 = s_i64_0;
                                            'blk_13: {
                                                if ops::i64_eq(l27, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l22, l27), l8);
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l28 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l29 = s_i32_0;
                                                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                                                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                                                    l30 = l29;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l31 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
                                                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                                                    l32 = l31;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l32);
                                                } else {
                                                }
                                            }
                                            l22 = ops::i64_add(l22, l27);
                                            continue 'blk_6;
                                        } else {
                                        }
                                    }
                                    'blk_15: {
                                        if ops::i32_eq(l25, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l26, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            l33 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l34 = s_i32_0;
                                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                                            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                                            l35 = l34;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l36 = s_i32_0;
                                            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                                            ops::i32_store(vm, 0, l36, 4u32, l35)?;
                                            l37 = l36;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l37);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l22 = ops::i64_add(l22, 4i64);
                } else {
                    'blk_17: {
                        if ops::i32_eq(l24, 248i32) != 0 {
                            l22 = ops::i64_add(l22, 5i64);
                        } else {
                            'blk_18: {
                                if ops::i32_lt_u(l24, 128i32) != 0 {
                                    l22 = ops::i64_add(l22, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l22, l8, host)?;
                                    l38 = s_i64_0;
                                    'blk_19: {
                                        if ops::i64_eq(l38, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l22, l38), l8);
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            l39 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                            l41 = l40;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l42 = s_i32_0;
                                            ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                                            ops::i32_store(vm, 0, l42, 4u32, l41)?;
                                            l43 = l42;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l43);
                                        } else {
                                        }
                                    }
                                    l22 = ops::i64_add(l22, l38);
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
    'blk_21: {
        'blk_22: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l22, l8)) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l22, host)?;
            l44 = ops::i32_and(s_i32_0, 255i32);
            'blk_23: {
                if ops::i32_eq(l44, 244i32) != 0 {
                    l45 = ops::i64_add(l22, 4i64);
                    'blk_24: {
                        if ops::i64_gt_u(l45, l8) != 0 {
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store8(vm, 0, l49, 0u32, l46)?;
                            ops::i32_store(vm, 0, l49, 4u32, l48)?;
                            l50 = l49;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l50);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 2i64), host)?;
                    l51 = ops::i32_and(s_i32_0, 255i32);
                    'blk_25: {
                        if ops::i32_le_u(ops::i32_sub(l51, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 1i64), host)?;
                            'blk_26: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l22, 3i64), host)?;
                                    l52 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_27: {
                                        if ops::i32_eq(l51, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l52, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l21 = 1i32;
                                            'blk_29: {
                                                if ops::i64_gt_u(l22, l20) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l20, l22, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l19, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l22 = l45;
                                            l20 = l22;
                                            'blk_30: {
                                                if ops::i64_ge_u(l22, l8) != 0 {
                                                    l53 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l54 = s_i32_0;
                                                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                                    l55 = l54;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                                    l57 = l56;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l57);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l22, l8, host)?;
                                            l58 = s_i64_0;
                                            'blk_31: {
                                                if ops::i64_eq(l58, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l22, l58), l8);
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l59 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l60 = s_i32_0;
                                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                                    l61 = l60;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l62 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                                                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                                                    l63 = l62;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l63);
                                                } else {
                                                }
                                            }
                                            l22 = ops::i64_add(l22, l58);
                                            continue 'blk_22;
                                        } else {
                                        }
                                    }
                                    'blk_33: {
                                        if ops::i32_eq(l51, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l52, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l64 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l65 = s_i32_0;
                                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                            l66 = l65;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l67 = s_i32_0;
                                            ops::i32_store8(vm, 0, l67, 0u32, l64)?;
                                            ops::i32_store(vm, 0, l67, 4u32, l66)?;
                                            l68 = l67;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l68);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    l22 = l45;
                } else {
                    'blk_35: {
                        if ops::i32_eq(l44, 248i32) != 0 {
                            l69 = ops::i64_add(l22, 5i64);
                            'blk_36: {
                                if ops::i64_gt_u(l69, l8) != 0 {
                                    l70 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                    l72 = l71;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l70)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                    l74 = l73;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l74);
                                } else {
                                }
                            }
                            l22 = l69;
                        } else {
                            'blk_37: {
                                if ops::i32_lt_u(l44, 128i32) != 0 {
                                    l22 = ops::i64_add(l22, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 8usize, l0, l22, l8, host)?;
                                    l75 = s_i64_0;
                                    'blk_38: {
                                        if ops::i64_eq(l75, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l22, l75), l8);
                                        }
                                    }
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            l76 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l77 = s_i32_0;
                                            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                            l78 = l77;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l79 = s_i32_0;
                                            ops::i32_store8(vm, 0, l79, 0u32, l76)?;
                                            ops::i32_store(vm, 0, l79, 4u32, l78)?;
                                            l80 = l79;
                                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                                            return Ok(l80);
                                        } else {
                                        }
                                    }
                                    l22 = ops::i64_add(l22, l75);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_22;
            break 'blk_22;
        }
    }
    'blk_40: {
        if ops::i32_eqz(l21) != 0 {
            l81 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 16i64, l8, host)?;
            l82 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l83 = s_i32_0;
            ops::i32_store8(vm, 0, l83, 0u32, l81)?;
            ops::i32_store(vm, 0, l83, 4u32, l82)?;
            l84 = l83;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l84);
        } else {
        }
    }
    'blk_41: {
        if ops::i64_gt_u(l8, l20) != 0 {
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l20, l8, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l19, s_i32_1, host)?;
        } else {
        }
    }
    l85 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l19, host)?;
    l86 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l87 = s_i32_0;
    ops::i32_store8(vm, 0, l87, 0u32, l85)?;
    ops::i32_store(vm, 0, l87, 4u32, l86)?;
    l88 = l87;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_5adb7b029ff8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_5adb7b029ff8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5adb7b029ff8_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0c8f0acb46f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, 0i64, 0i64, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_531cb428cdfd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_le_u(l1, l2) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = ops::i64_le_u(l2, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_f93825ff42f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            'blk_2: {
                if ops::i64_eq(l4, 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l5 = s_i32_0;
                    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
                    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
                    l6 = l5;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l6);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l4, host)?;
            l7 = s_i32_0;
            l8 = 0i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l8, l4)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l1, l8, host)?;
                    l9 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l10, 16u32, l9)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l8, 1i64, host)?;
                    l8 = s_i64_0;
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
            l11 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l12 = s_i32_0;
    l13 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_le_u(l13, l4)) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, l13, host)?;
            l14 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l14, l3) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l13, l4, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, s_i32_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                    l15 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l15);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l14, l3, host)?;
            l16 = s_i64_0;
            l17 = 0i32;
            l18 = 0i64;
            l19 = 0i64;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    'blk_10: {
                        if ops::i32_eqz(l17) != 0 {
                            s_i32_0 = ops::i64_le_u(l19, l16);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_8;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, l19, host)?;
                    l20 = s_i64_0;
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l20, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l20, s_i64_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l0, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l17 = 1i32;
                            l18 = l19;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l19, 1i64, host)?;
                            l19 = s_i64_0;
                        }
                    }
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            'blk_12: {
                if l17 != 0 {
                    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, l18, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l13, s_i64_3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, l18, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, s_i64_0, l3, host)?;
                    l13 = s_i64_0;
                } else {
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l1, l13, l4, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, s_i32_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
                    l21 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l21);
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, l22, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_ae768b44b40e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, 1i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, l6, host)?;
    l7 = s_i64_0;
    l8 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_4: {
                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l7, ops::i64_extend_i32_u(s_i32_1), host)?;
                l7 = s_i64_0;
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l7, host)?;
    l13 = s_i32_0;
    l14 = 0i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l14, l3)) != 0 {
                break 'blk_5;
            }
            'blk_7: {
                if ops::i64_gt_u(l14, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, l0, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l13, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l14, 1i64, host)?;
            l14 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_e809547ae09e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l0, 647i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 256i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_4: {
                if ops::i32_ge_u(l0, 260i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 263i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 268i32);
                }
            }
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l0, 275i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_8: {
                if ops::i32_eq(l0, 276i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_9: {
                        if ops::i32_eq(l0, 279i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 280i32);
                        }
                    }
                }
            }
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l4);
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l0, 307i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_12: {
                if ops::i32_ge_u(l0, 310i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 312i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 316i32);
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l5);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_ge_u(l0, 514i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 515i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_17: {
                if ops::i32_ge_u(l0, 540i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 541i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_19: {
                        if ops::i32_ge_u(l0, 559i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l0, 560i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_20: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    'blk_21: {
        if ops::i32_eq(l0, 565i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_22: {
                if ops::i32_ge_u(l0, 584i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 585i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 610i32);
                }
            }
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l0, 616i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_26: {
                if ops::i32_eq(l0, 638i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 2239i32);
                }
            }
        }
    }
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_2023b3c2910a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 199i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 203i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_ge_u(l0, 207i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l0, 212i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 214i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_eq(l0, 215i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l0, 1424i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_8: {
                                if ops::i32_eq(l0, 1425i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l0, 1426i32);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_22efee3cb534(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 517i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 518i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 584i32);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 586i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_5: {
                if ops::i32_eq(l0, 610i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 646i32);
                }
            }
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_8fa8a13185b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l0, 2512i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2546i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_ge_u(l0, 2580i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l0, 2585i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 2616i32);
                }
            }
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_a868dc6bcc7c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            s_i32_0 = ops::i32_eq(l0, 640i32);
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    'blk_13: {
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
    pub fn f_ea4409626d6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 211i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 212i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l0, 345i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 484i32);
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l1) != 0 {
            s_i32_0 = ops::i32_eq(l0, 199i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_c8e4616dfc06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 65i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 90i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = ops::i32_and(ops::i32_add(l3, 32i32), 255i32);
        } else {
        }
    }
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 65i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 90i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = ops::i32_and(ops::i32_add(l4, 32i32), 255i32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_8926cbb3f89b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 195i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_ge_u(l2, 127i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l2, 190i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_bd17cf8c1d6d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l1, 0i64, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
            l4 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l9 = s_i64_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i64_lt_u(l9, l8) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l9, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 204i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_5: {
        if ops::i64_lt_u(l9, l8) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l9, 1i64, host)?;
        } else {
            s_i64_0 = l8;
        }
    }
    l10 = s_i64_0;
    l11 = l10;
    l12 = 21i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_2d73c45aa1b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
                    l7 = s_i64_0;
                    'blk_4: {
                        if ops::i64_lt_u(l7, l2) != 0 {
                            s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l5, host)?;
                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
                            s_i64_2 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_2, host)?;
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, s_i64_1, host)?;
                            l4 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 2i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l5, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, s_i64_1, host)?;
                            l4 = s_i64_0;
                            l3 = l2;
                        }
                    }
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 203i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                            l8 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                            l3 = s_i64_0;
                            s_i64_1 = ops::i64_load(vm, 0, l8, 8u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, s_i64_1, host)?;
                            l4 = s_i64_0;
                        } else {
                            s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l5, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l4, s_i64_1, host)?;
                            l4 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = l4;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_b94e7b5712d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                    l7 = s_i64_0;
                    'blk_4: {
                        if ops::i64_ge_u(l7, l2) != 0 {
                            l8 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l9 = s_i32_0;
                            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                            l10 = l9;
                            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                            l11 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store8(vm, 0, l12, 0u32, l8)?;
                            ops::i32_store(vm, 0, l12, 4u32, l10)?;
                            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
                            l13 = l12;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l13);
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l5, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 2i64, host)?;
                    l4 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 203i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l0, l4, 0i64, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l15 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                    l17 = l16;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l18 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store8(vm, 0, l19, 0u32, l15)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store8(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l20);
                                } else {
                                }
                            }
                            s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                            l21 = s_i64_0;
                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l4, l21, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                            l4 = l21;
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l6, 204i32) != 0 {
                                    l22 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    l24 = l23;
                                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store8(vm, 0, l26, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l26, 4u32, l24)?;
                                    ops::i32_store8(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l27);
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l5, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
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
    l28 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l29 = s_i32_0;
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store8(vm, 0, l31, 0u32, l28)?;
    ops::i32_store(vm, 0, l31, 4u32, l29)?;
    ops::i32_store8(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l32);
    }

    #[inline(never)]
    pub fn f_2e789e4b6941(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                    l7 = s_i64_0;
                    'blk_4: {
                        if ops::i64_lt_u(l7, l2) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l5, host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 2i64, host)?;
                            l4 = s_i64_0;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 255i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l5, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        }
                    }
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 203i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l0, l4, 0i64, host)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                                    l9 = s_i64_0;
                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l4, l9, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                    l4 = l9;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 255i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l5, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                }
                            }
                        } else {
                            'blk_7: {
                                if ops::i32_eq(l6, 204i32) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 255i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l5, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l5, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                                    l4 = s_i64_0;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l3, host)?;
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_be2793a0cf3d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 2i64, host)?;
                    'blk_4: {
                        if ops::i64_lt_u(s_i64_0, l2) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 2i64, host)?;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l7 = s_i64_0;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l4, l7, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, s_i32_1, host)?;
                    l4 = l7;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 203i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l8 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l8, 0u32)?;
                            l9 = s_i64_0;
                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l0, l4, l9, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, s_i32_1, host)?;
                            l4 = l9;
                        } else {
                            l10 = l5;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                            l11 = s_i32_1;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l11, 16u32, l10)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l3, l11, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
                            l4 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_9b294a19f372(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, ops::i64_extend_i32_u(s_i32_1), host)?;
            l4 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l4, host)?;
    l6 = s_i32_0;
    l7 = l1;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_3;
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l6, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l6, host)?;
    l8 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_789a9f36787d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l7 = l4;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_le_u(l9, l6)) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, l9, host)?;
            l10 = s_i64_0;
            'blk_4: {
                if ops::i64_lt_u(l10, l5) != 0 {
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l4, l9, l6, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
                    l11 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l11);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, l5, host)?;
            l12 = s_i64_0;
            l13 = 0i32;
            l14 = 0i64;
            l15 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i32_eqz(l13) != 0 {
                            s_i32_0 = ops::i64_le_u(l15, l12);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l9, l15, host)?;
                    l16 = s_i64_0;
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l16, l5, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l4, l16, s_i64_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l3, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l13 = 1i32;
                            l14 = l15;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l15, 1i64, host)?;
                            l15 = s_i64_0;
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_9: {
                if l13 != 0 {
                    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l9, l14, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l4, l9, s_i64_3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l9, l14, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, s_i64_0, l5, host)?;
                    l9 = s_i64_0;
                } else {
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l4, l9, l6, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
                    l17 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l17);
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, l18, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l19 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_dc0278cf9327(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_b628ba0d8a8a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l5)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
    }

    #[inline(never)]
    pub fn f_b628ba0d8a8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b628ba0d8a8a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f26a1a69752e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_5ea1e25cd530(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_ge_u(l2, 16i64) != 0 {
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i64_store(vm, 0, l7, 8u32, l5)?;
            ops::i64_store(vm, 0, l7, 16u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l9 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, 1i64, host)?;
    l10 = s_i64_0;
    l11 = 0i64;
    l12 = 0i32;
    l13 = 0i64;
    l14 = 0i64;
    l15 = 0i32;
    l16 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            'blk_4: {
                if ops::i32_eqz(l16) != 0 {
                    s_i32_0 = ops::i64_lt_u(l10, l9);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
            l18 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l18, 204i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                    l16 = 1i32;
                } else {
                    'blk_6: {
                        if ops::i32_eqz(l15) != 0 {
                            s_i32_0 = ops::i32_eq(l18, 255i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 1i64, host)?;
                            l19 = s_i64_0;
                            'blk_8: {
                                if ops::i64_ge_u(l19, l9) != 0 {
                                    l20 = 0i32;
                                    l21 = 0i64;
                                    l22 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                                    ops::i64_store(vm, 0, l23, 8u32, l21)?;
                                    ops::i64_store(vm, 0, l23, 16u32, l22)?;
                                    l24 = l23;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l24);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l17, host)?;
                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l19, host)?;
                            s_i64_2 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_2, host)?;
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, s_i64_2, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l11, s_i64_1, host)?;
                            l11 = s_i64_0;
                            l12 = 1i32;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 2i64, host)?;
                            l10 = s_i64_0;
                        } else {
                            'blk_9: {
                                if ops::i32_eqz(l15) != 0 {
                                    s_i32_0 = ops::i32_eq(l18, 203i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l2, 1i64, host)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_5ea1e25cd530(vm, dispatch, g_map, c_map, l0, l10, s_i64_2, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                                    'blk_11: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l26 = 0i32;
                                            l27 = 0i64;
                                            l28 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                            l29 = s_i32_0;
                                            ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                                            ops::i64_store(vm, 0, l29, 8u32, l27)?;
                                            ops::i64_store(vm, 0, l29, 16u32, l28)?;
                                            l30 = l29;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l30);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l25, 8u32)?;
                                    l31 = s_i64_0;
                                    l32 = l10;
                                    'blk_12: {
                                        'blk_13: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l32, l31)) != 0 {
                                                break 'blk_12;
                                            }
                                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l32, host)?;
                                            s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_1, host)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l11, s_i64_1, host)?;
                                            l11 = s_i64_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l32, 1i64, host)?;
                                            l32 = s_i64_0;
                                            continue 'blk_13;
                                            break 'blk_13;
                                        }
                                    }
                                    l12 = 1i32;
                                    l10 = l31;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            l15 = 1i32;
                                            'blk_15: {
                                                if ops::i32_eq(l18, 195i32) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l14, 1i64, host)?;
                                                    l14 = s_i64_0;
                                                } else {
                                                    'blk_16: {
                                                        if ops::i64_gt_u(l14, 0i64) != 0 {
                                                            l33 = 0i32;
                                                            l34 = 0i64;
                                                            l35 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                                            l36 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                                                            ops::i64_store(vm, 0, l36, 8u32, l34)?;
                                                            ops::i64_store(vm, 0, l36, 16u32, l35)?;
                                                            l37 = l36;
                                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                            return Ok(l37);
                                                        } else {
                                                        }
                                                    }
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l13, 1i64, host)?;
                                            l13 = s_i64_0;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 1i64, host)?;
                                            l10 = s_i64_0;
                                        } else {
                                            'blk_17: {
                                                if l15 != 0 {
                                                    l38 = 0i32;
                                                    l39 = 0i64;
                                                    l40 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                                    l41 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                                                    ops::i64_store(vm, 0, l41, 8u32, l39)?;
                                                    ops::i64_store(vm, 0, l41, 16u32, l40)?;
                                                    l42 = l41;
                                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                                    return Ok(l42);
                                                } else {
                                                    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l17, host)?;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l11, s_i64_1, host)?;
                                                    l11 = s_i64_0;
                                                    l12 = 1i32;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l10, 1i64, host)?;
                                                    l10 = s_i64_0;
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
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_18: {
        if ops::i32_eqz(l16) != 0 {
            l43 = 0i32;
            l44 = 0i64;
            l45 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l43)?;
            ops::i64_store(vm, 0, l46, 8u32, l44)?;
            ops::i64_store(vm, 0, l46, 16u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l47);
        } else {
        }
    }
    'blk_19: {
        if ops::i64_ne(ops::i64_and(l13, 3i64), 0i64) != 0 {
            l48 = 0i32;
            l49 = 0i64;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
            ops::i64_store(vm, 0, l51, 8u32, l49)?;
            ops::i64_store(vm, 0, l51, 16u32, l50)?;
            l52 = l51;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l52);
        } else {
        }
    }
    'blk_20: {
        if ops::i64_gt_u(l14, 2i64) != 0 {
            l53 = 0i32;
            l54 = 0i64;
            l55 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l53)?;
            ops::i64_store(vm, 0, l56, 8u32, l54)?;
            ops::i64_store(vm, 0, l56, 16u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l57);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 7usize, l13, 2i32, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, s_i64_0, 3i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, s_i64_0, l14, host)?;
    l58 = s_i64_0;
    'blk_21: {
        if l12 != 0 {
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l11, l58, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, 37i64, s_i64_1, host)?;
        } else {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, 21i64, l58, host)?;
        }
    }
    l59 = s_i64_0;
    l60 = 1i32;
    l61 = l10;
    l62 = l59;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l63 = s_i32_0;
    ops::i32_store8(vm, 0, l63, 0u32, l60)?;
    ops::i64_store(vm, 0, l63, 8u32, l61)?;
    ops::i64_store(vm, 0, l63, 16u32, l62)?;
    l64 = l63;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_9ff16aba9fb7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 1114111i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                } else {
                    s_i32_0 = l8;
                }
            }
            l9 = s_i32_0;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l11)?;
            l13 = l12;
            l14 = 0i64;
            l15 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l6)?;
            ops::i32_store(vm, 0, l18, 4u32, l9)?;
            ops::i32_store(vm, 0, l18, 8u32, l10)?;
            ops::i32_store(vm, 0, l18, 12u32, l13)?;
            ops::i32_store(vm, 0, l18, 16u32, l17)?;
            s_i32_0 = l18;
        } else {
            l19 = 2228223i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l21, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l22 = 1114112i64;
                    l23 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l24 = s_i32_1;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l24, host)?;
                    l25 = s_i32_0;
                    l26 = 1i32;
                    l27 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
                    l28 = s_i32_0;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                        } else {
                            s_i32_0 = l29;
                        }
                    }
                    l30 = s_i32_0;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l31)?;
                    l33 = l32;
                    l34 = 0i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l26)?;
                    ops::i32_store(vm, 0, l38, 4u32, l27)?;
                    ops::i32_store(vm, 0, l38, 8u32, l30)?;
                    ops::i32_store(vm, 0, l38, 12u32, l33)?;
                    ops::i32_store(vm, 0, l38, 16u32, l37)?;
                    s_i32_0 = l38;
                } else {
                    l39 = 3342335i64;
                    l40 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_1;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l41, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l42 = 2228224i64;
                            l43 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_1;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l44, host)?;
                            l45 = s_i32_0;
                            l46 = 2i32;
                            l47 = 0i32;
                            l48 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l45, host)?;
                            l49 = s_i32_0;
                            l50 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                                } else {
                                    s_i32_0 = l50;
                                }
                            }
                            l51 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store(vm, 0, l52, 0u32, l51)?;
                            l53 = l52;
                            l54 = 0i64;
                            l55 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i64_store(vm, 0, l56, 0u32, l54)?;
                            ops::i64_store(vm, 0, l56, 8u32, l55)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l46)?;
                            ops::i32_store(vm, 0, l58, 4u32, l47)?;
                            ops::i32_store(vm, 0, l58, 8u32, l48)?;
                            ops::i32_store(vm, 0, l58, 12u32, l53)?;
                            ops::i32_store(vm, 0, l58, 16u32, l57)?;
                            s_i32_0 = l58;
                        } else {
                            l59 = 3i32;
                            l60 = 0i32;
                            l61 = 0i32;
                            l62 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, l62)?;
                            l64 = l63;
                            l65 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, l59)?;
                            ops::i32_store(vm, 0, l66, 4u32, l60)?;
                            ops::i32_store(vm, 0, l66, 8u32, l61)?;
                            ops::i32_store(vm, 0, l66, 12u32, l64)?;
                            ops::i32_store(vm, 0, l66, 16u32, l65)?;
                            s_i32_0 = l66;
                        }
                    }
                }
            }
        }
    }
    l67 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_05ca1b50312b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 1114111i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l2;
    let __t1 = l6;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_05ca1b50312b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_05ca1b50312b_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bfcb5566f397(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_110dbc0ca747(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_192b42f39b91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_3951301054cf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 3i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 16u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            l5 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_57cef4532dcc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l8 = s_i32_0;
            l9 = 0i32;
            l10 = 0i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = 5i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l9)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_1edc2f5fef64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_gt_u(l0, 1114111i32) != 0 {
            l2 = 0i32;
            l3 = 0i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 10i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l2)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l10 = s_i32_0;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store8(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_9d83e1a2f3b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_gt_u(l0, 1114111i32) != 0 {
            l2 = 0i32;
            l3 = 0i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 8i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l2)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 1i32;
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, s_i32_1, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    l15 = 0i64;
                    l16 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = l17;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 8u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l14)?;
                    ops::i32_store(vm, 0, l20, 4u32, l18)?;
                    ops::i32_store8(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l21);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l22 = s_i32_0;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l9)?;
            ops::i32_store(vm, 0, l24, 4u32, l22)?;
            ops::i32_store8(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = l24;
        }
    }
    l25 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_f55db4d3b2ec_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 2228224i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, s_i32_1, host)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l5;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_f55db4d3b2ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f55db4d3b2ec_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_619aebf7594c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l11, l3)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 0i32;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l19);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l20, host)?;
                    l21 = s_i32_0;
                    l22 = 48i64;
                    l23 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_1;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l24, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l25 = 57i64;
                            l26 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l27 = s_i32_1;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l21, l27, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l28 = 0i32;
                            l29 = 0i64;
                            l30 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, l28)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            l34 = l33;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l34);
                        } else {
                        }
                    }
                }
            }
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l36 = 0i64;
    l37 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    l35 = l38;
    l39 = l1;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l39, l3)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l41 = 0i32;
                    l42 = 0i64;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l41)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    l47 = l46;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l47);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l48, host)?;
                    l49 = 48i64;
                    l50 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l51 = s_i32_1;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l51, host)?;
                    l52 = s_i32_0;
                    l53 = 10i64;
                    l54 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_1;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l55, host)?;
                    l56 = s_i32_0;
                    l57 = l56;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 8u32)?;
                            l58 = s_i32_0;
                            l59 = 1i32;
                            l60 = 0i64;
                            l61 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                            l63 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, l59)?;
                            ops::i32_store(vm, 0, l64, 4u32, l63)?;
                            l65 = l64;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l65);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l66, l52, host)?;
                            l67 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 8u32)?;
                                    l68 = s_i32_0;
                                    l69 = 1i32;
                                    l70 = 0i64;
                                    l71 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    l73 = l72;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, l69)?;
                                    ops::i32_store(vm, 0, l74, 4u32, l73)?;
                                    l75 = l74;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l75);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                                    l76 = s_i32_0;
                                    l35 = l76;
                                }
                            }
                        }
                    }
                }
            }
            l39 = ops::i64_add(l39, 1i64);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l77 = 2i32;
    l78 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l79 = s_i32_0;
    ops::i32_store(vm, 0, l79, 0u32, l77)?;
    ops::i32_store(vm, 0, l79, 4u32, l78)?;
    l80 = l79;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l80);
    }

    #[inline(never)]
    pub fn f_06e18e3ee2ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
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
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l3)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l10 = 0i32;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    l13 = l12;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l13);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
                    l15 = s_i32_0;
                    l16 = 48i64;
                    l17 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_1;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l18, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l19 = 57i64;
                            l20 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l21 = s_i32_1;
                            ops::i64_store(vm, 0, l21, 0u32, l19)?;
                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l21, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l22 = s_i32_0;
                    l23 = 97i64;
                    l24 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_1;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l25, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l26 = 102i64;
                            l27 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l28 = s_i32_1;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l28, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l29 = s_i32_0;
                    'blk_7: {
                        if l22 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l29;
                        }
                    }
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l30 = 0i32;
                            l31 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l30)?;
                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
                            l33 = l32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l33);
                        } else {
                        }
                    }
                }
            }
            l8 = ops::i64_add(l8, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l34 = 0i32;
    l35 = l1;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l35, l3)) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l37 = 0i32;
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l37)?;
                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l40);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l41, host)?;
                    l42 = s_i32_0;
                    l43 = 57i64;
                    l44 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l45 = s_i32_1;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l42, l45, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l46 = 48i64;
                            l47 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l48 = s_i32_1;
                            ops::i64_store(vm, 0, l48, 0u32, l46)?;
                            ops::i64_store(vm, 0, l48, 8u32, l47)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l48, host)?;
                        } else {
                            l49 = 87i64;
                            l50 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l51 = s_i32_1;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l51, host)?;
                        }
                    }
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l52, host)?;
                    l53 = s_i32_0;
                    l54 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                        } else {
                            s_i32_0 = l54;
                        }
                    }
                    l55 = s_i32_0;
                    l56 = l34;
                    l57 = 16i32;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(l56), ops::i64_extend_i32_u(l57), host)?;
                    l58 = s_i64_0;
                    'blk_14: {
                        if ops::i64_le_u(l58, 4294967295i64) != 0 {
                            l59 = 1i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l58, host)?;
                            l60 = s_i32_0;
                            l61 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                            ops::i32_store(vm, 0, l62, 4u32, l60)?;
                            ops::i32_store8(vm, 0, l62, 8u32, l61)?;
                            s_i32_0 = l62;
                        } else {
                            l63 = 0i32;
                            l64 = 0i32;
                            l65 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store8(vm, 0, l66, 0u32, l63)?;
                            ops::i32_store(vm, 0, l66, 4u32, l64)?;
                            ops::i32_store8(vm, 0, l66, 8u32, l65)?;
                            s_i32_0 = l66;
                        }
                    }
                    l67 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 8u32)?;
                            l68 = s_i32_0;
                            l69 = 1i32;
                            l70 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, l69)?;
                            ops::i32_store(vm, 0, l71, 4u32, l70)?;
                            l72 = l71;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l72);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                            l73 = s_i32_0;
                            l74 = l73;
                            l75 = l55;
                            l76 = ops::i32_add(l74, l75);
                            'blk_16: {
                                if ops::i32_ge_u(l76, l74) != 0 {
                                    l77 = 1i32;
                                    l78 = l76;
                                    l79 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store8(vm, 0, l80, 0u32, l77)?;
                                    ops::i32_store(vm, 0, l80, 4u32, l78)?;
                                    ops::i32_store8(vm, 0, l80, 8u32, l79)?;
                                    s_i32_0 = l80;
                                } else {
                                    l81 = 0i32;
                                    l82 = 0i32;
                                    l83 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store8(vm, 0, l84, 0u32, l81)?;
                                    ops::i32_store(vm, 0, l84, 4u32, l82)?;
                                    ops::i32_store8(vm, 0, l84, 8u32, l83)?;
                                    s_i32_0 = l84;
                                }
                            }
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l85, 8u32)?;
                                    l86 = s_i32_0;
                                    l87 = 1i32;
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, l87)?;
                                    ops::i32_store(vm, 0, l89, 4u32, l88)?;
                                    l90 = l89;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l90);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
                                    l91 = s_i32_0;
                                    l34 = l91;
                                }
                            }
                        }
                    }
                }
            }
            l35 = ops::i64_add(l35, 1i64);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l92 = 2i32;
    l93 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i32_store(vm, 0, l94, 4u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_8ab902086435(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = l2;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            l4 = ops::i64_sub(l4, 1i64);
            l5 = l0;
            l6 = l4;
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
                    l11 = 0i64;
                    l12 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l13 = s_i32_0;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = l13;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l10)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                }
            }
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l17 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l17, host)?;
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_ed57a825b057_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 48i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 40i64, host)?;
    l11 = s_i32_0;
    l12 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l15, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l16 = 10i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l18, host)?;
            l19 = s_i32_0;
            l20 = 0i64;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                } else {
                    s_i32_0 = l23;
                }
            }
            l24 = s_i32_0;
            l25 = 48i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l27, l24, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l11, s_i32_1, host)?;
            l28 = 10i64;
            l29 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_1;
            ops::i64_store(vm, 0, l30, 0u32, l28)?;
            ops::i64_store(vm, 0, l30, 8u32, l29)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l12, l30, host)?;
            l31 = s_i32_0;
            l32 = 0i64;
            l33 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                } else {
                    s_i32_0 = l35;
                }
            }
            l12 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
    l36 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l36;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_ed57a825b057(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ed57a825b057_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bed4f4528c3a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 0i32) != 0 {
            l2 = 48i64;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l8 = s_i32_0;
    l9 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_gt_u(l9, 0i32)) != 0 {
                break 'blk_2;
            }
            l10 = ops::i32_and(l9, 15i32);
            'blk_4: {
                if ops::i32_lt_u(l10, 10i32) != 0 {
                    s_i32_0 = ops::i32_add(48i32, l10);
                } else {
                    s_i32_0 = ops::i32_add(87i32, l10);
                }
            }
            l11 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
            l12 = l9;
            l13 = 16i32;
            'blk_5: {
                if ops::i32_eq(l13, 0i32) != 0 {
                    l14 = 0i32;
                    l15 = 0i32;
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l14)?;
                    ops::i32_store(vm, 0, l17, 4u32, l15)?;
                    ops::i32_store8(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = l17;
                } else {
                    l18 = 1i32;
                    s_i32_0 = ops::i32_div_u(l12, l13)?;
                    l19 = s_i32_0;
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l19)?;
                    ops::i32_store8(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            l23 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                } else {
                    s_i32_0 = l23;
                }
            }
            l9 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l24;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_bed4f4528c3a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bed4f4528c3a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_923b22a31195(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i32_0;
    l3 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l5)?;
            l7 = l6;
            l8 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
            l11 = 102i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, l15)?;
                    l17 = l16;
                    l18 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l14)?;
                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = l19;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l21 = 0i32;
                            l22 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, l22)?;
                            l24 = l23;
                            l25 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store8(vm, 0, l26, 0u32, l21)?;
                            ops::i32_store(vm, 0, l26, 4u32, l24)?;
                            ops::i32_store8(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = l26;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l27 = 0i32;
                                    l28 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l28)?;
                                    l30 = l29;
                                    l31 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store8(vm, 0, l32, 0u32, l27)?;
                                    ops::i32_store(vm, 0, l32, 4u32, l30)?;
                                    ops::i32_store8(vm, 0, l32, 8u32, l31)?;
                                    s_i32_0 = l32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l33 = s_i32_0;
                                    l34 = 1114111i64;
                                    l35 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l36 = s_i32_1;
                                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l33, l36, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l37 = 0i32;
                                            l38 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store(vm, 0, l39, 0u32, l38)?;
                                            l40 = l39;
                                            l41 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l42 = s_i32_0;
                                            ops::i32_store8(vm, 0, l42, 0u32, l37)?;
                                            ops::i32_store(vm, 0, l42, 4u32, l40)?;
                                            ops::i32_store8(vm, 0, l42, 8u32, l41)?;
                                            s_i32_0 = l42;
                                        } else {
                                            l43 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l33, host)?;
                                            l44 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l45 = 0i32;
                                                    l46 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l47 = s_i32_0;
                                                    ops::i32_store(vm, 0, l47, 0u32, l46)?;
                                                    l48 = l47;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 8u32)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l50, 0u32, l45)?;
                                                    ops::i32_store(vm, 0, l50, 4u32, l48)?;
                                                    ops::i32_store8(vm, 0, l50, 8u32, l49)?;
                                                    l51 = l50;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l51);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                            l52 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l53 = s_i32_0;
                                            ops::i32_store(vm, 0, l53, 0u32, l52)?;
                                            l54 = l53;
                                            l55 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i32_store8(vm, 0, l56, 0u32, l43)?;
                                            ops::i32_store(vm, 0, l56, 4u32, l54)?;
                                            ops::i32_store8(vm, 0, l56, 8u32, l55)?;
                                            s_i32_0 = l56;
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
    l57 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l57);
    }

    #[inline(never)]
    pub fn f_c6d7c5850211_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    l1 = s_i32_0;
    l2 = 102i64;
    l3 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l7 = l6;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l9;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
    }

    #[inline(never)]
    pub fn f_c6d7c5850211(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c6d7c5850211_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a9f78c6a20d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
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
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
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
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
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
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
            l11 = s_i32_0;
            l12 = 102i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l14, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l16 = 0i32;
                            l17 = 0i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            l21 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l16)?;
                            ops::i32_store(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store8(vm, 0, l22, 8u32, l21)?;
                            s_i32_0 = l22;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l23 = 0i32;
                                    l24 = 0i64;
                                    l25 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    l28 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store8(vm, 0, l29, 0u32, l23)?;
                                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store8(vm, 0, l29, 8u32, l28)?;
                                    s_i32_0 = l29;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                    l30 = s_i32_0;
                                    l31 = 1114111i64;
                                    l32 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l33 = s_i32_1;
                                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l33, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l34 = 0i32;
                                            l35 = 0i64;
                                            l36 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l37 = s_i32_0;
                                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                            l38 = l37;
                                            l39 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l40 = s_i32_0;
                                            ops::i32_store8(vm, 0, l40, 0u32, l34)?;
                                            ops::i32_store(vm, 0, l40, 4u32, l38)?;
                                            ops::i32_store8(vm, 0, l40, 8u32, l39)?;
                                            s_i32_0 = l40;
                                        } else {
                                            l41 = 1i32;
                                            l42 = 2228224i64;
                                            l43 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l44 = s_i32_0;
                                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l44, l30, host)?;
                                            l45 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l46 = 0i32;
                                                    l47 = 0i64;
                                                    l48 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l49 = s_i32_0;
                                                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                                                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                                    l50 = l49;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 8u32)?;
                                                    l51 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l46)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l50)?;
                                                    ops::i32_store8(vm, 0, l52, 8u32, l51)?;
                                                    l53 = l52;
                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                    return Ok(l53);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                            l54 = s_i32_0;
                                            l55 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i32_store8(vm, 0, l56, 0u32, l41)?;
                                            ops::i32_store(vm, 0, l56, 4u32, l54)?;
                                            ops::i32_store8(vm, 0, l56, 8u32, l55)?;
                                            s_i32_0 = l56;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    l57 = 117i64;
                    l58 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_1;
                    ops::i64_store(vm, 0, l59, 0u32, l57)?;
                    ops::i64_store(vm, 0, l59, 8u32, l58)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l59, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, 1i64, host)?;
                            l60 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    l61 = 0i32;
                                    l62 = 0i64;
                                    l63 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                    ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                    l65 = l64;
                                    l66 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store8(vm, 0, l67, 0u32, l61)?;
                                    ops::i32_store(vm, 0, l67, 4u32, l65)?;
                                    ops::i32_store8(vm, 0, l67, 8u32, l66)?;
                                    s_i32_0 = l67;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            l68 = 0i32;
                                            l69 = 0i64;
                                            l70 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l71 = s_i32_0;
                                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                                            l72 = l71;
                                            l73 = 10i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l74 = s_i32_0;
                                            ops::i32_store8(vm, 0, l74, 0u32, l68)?;
                                            ops::i32_store(vm, 0, l74, 4u32, l72)?;
                                            ops::i32_store8(vm, 0, l74, 8u32, l73)?;
                                            s_i32_0 = l74;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                                            l75 = s_i32_0;
                                            'blk_10: {
                                                if ops::i32_gt_u(l75, 1114111i32) != 0 {
                                                    l76 = 0i32;
                                                    l77 = 0i64;
                                                    l78 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l79 = s_i32_0;
                                                    ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                                    ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                                    l80 = l79;
                                                    l81 = 10i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l82 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l82, 0u32, l76)?;
                                                    ops::i32_store(vm, 0, l82, 4u32, l80)?;
                                                    ops::i32_store8(vm, 0, l82, 8u32, l81)?;
                                                    s_i32_0 = l82;
                                                } else {
                                                    l83 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l75, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                    l84 = s_i32_0;
                                                    l85 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l86 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l86, 0u32, l83)?;
                                                    ops::i32_store(vm, 0, l86, 4u32, l84)?;
                                                    ops::i32_store8(vm, 0, l86, 8u32, l85)?;
                                                    s_i32_0 = l86;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            l87 = 108i64;
                            l88 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l89 = s_i32_1;
                            ops::i64_store(vm, 0, l89, 0u32, l87)?;
                            ops::i64_store(vm, 0, l89, 8u32, l88)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l89, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                                    l90 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            l91 = 0i32;
                                            l92 = 0i64;
                                            l93 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l94 = s_i32_0;
                                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                            l95 = l94;
                                            l96 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l97 = s_i32_0;
                                            ops::i32_store8(vm, 0, l97, 0u32, l91)?;
                                            ops::i32_store(vm, 0, l97, 4u32, l95)?;
                                            ops::i32_store8(vm, 0, l97, 8u32, l96)?;
                                            s_i32_0 = l97;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                                            'blk_13: {
                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                    l98 = 0i32;
                                                    l99 = 0i64;
                                                    l100 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l101 = s_i32_0;
                                                    ops::i64_store(vm, 0, l101, 0u32, l99)?;
                                                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                                    l102 = l101;
                                                    l103 = 5i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l104 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l104, 0u32, l98)?;
                                                    ops::i32_store(vm, 0, l104, 4u32, l102)?;
                                                    ops::i32_store8(vm, 0, l104, 8u32, l103)?;
                                                    s_i32_0 = l104;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
                                                    l105 = s_i32_0;
                                                    l106 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l105, host)?;
                                                    l107 = s_i32_0;
                                                    l108 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l109 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l109, 0u32, l106)?;
                                                    ops::i32_store(vm, 0, l109, 4u32, l107)?;
                                                    ops::i32_store8(vm, 0, l109, 8u32, l108)?;
                                                    s_i32_0 = l109;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 0i64, host)?;
                                    l110 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                                    'blk_14: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            l111 = 0i32;
                                            l112 = 0i64;
                                            l113 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l114 = s_i32_0;
                                            ops::i64_store(vm, 0, l114, 0u32, l112)?;
                                            ops::i64_store(vm, 0, l114, 8u32, l113)?;
                                            l115 = l114;
                                            l116 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l117 = s_i32_0;
                                            ops::i32_store8(vm, 0, l117, 0u32, l111)?;
                                            ops::i32_store(vm, 0, l117, 4u32, l115)?;
                                            ops::i32_store8(vm, 0, l117, 8u32, l116)?;
                                            s_i32_0 = l117;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                                            'blk_15: {
                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                    l118 = 0i32;
                                                    l119 = 0i64;
                                                    l120 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l121 = s_i32_0;
                                                    ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                                    l122 = l121;
                                                    l123 = 8i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l124 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l124, 0u32, l118)?;
                                                    ops::i32_store(vm, 0, l124, 4u32, l122)?;
                                                    ops::i32_store8(vm, 0, l124, 8u32, l123)?;
                                                    s_i32_0 = l124;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l110, 4u32)?;
                                                    l125 = s_i32_0;
                                                    l126 = 1114111i64;
                                                    l127 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l128 = s_i32_1;
                                                    ops::i64_store(vm, 0, l128, 0u32, l126)?;
                                                    ops::i64_store(vm, 0, l128, 8u32, l127)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l125, l128, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l129 = 0i32;
                                                            l130 = 0i64;
                                                            l131 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l132 = s_i32_0;
                                                            ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                                            ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                                            l133 = l132;
                                                            l134 = 8i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l135 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l135, 0u32, l129)?;
                                                            ops::i32_store(vm, 0, l135, 4u32, l133)?;
                                                            ops::i32_store8(vm, 0, l135, 8u32, l134)?;
                                                            s_i32_0 = l135;
                                                        } else {
                                                            l136 = 1i32;
                                                            l137 = 1114112i64;
                                                            l138 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l139 = s_i32_0;
                                                            ops::i64_store(vm, 0, l139, 0u32, l137)?;
                                                            ops::i64_store(vm, 0, l139, 8u32, l138)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l139, l125, host)?;
                                                            l140 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l140, 0u32)?;
                                                            'blk_17: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l141 = 0i32;
                                                                    l142 = 0i64;
                                                                    l143 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l144 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l144, 0u32, l142)?;
                                                                    ops::i64_store(vm, 0, l144, 8u32, l143)?;
                                                                    l145 = l144;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l140, 8u32)?;
                                                                    l146 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l147 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l147, 0u32, l141)?;
                                                                    ops::i32_store(vm, 0, l147, 4u32, l145)?;
                                                                    ops::i32_store8(vm, 0, l147, 8u32, l146)?;
                                                                    l148 = l147;
                                                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                                                    return Ok(l148);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l140, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                            l149 = s_i32_0;
                                                            l150 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l151 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l151, 0u32, l136)?;
                                                            ops::i32_store(vm, 0, l151, 4u32, l149)?;
                                                            ops::i32_store8(vm, 0, l151, 8u32, l150)?;
                                                            s_i32_0 = l151;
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
    l152 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l152);
    }

    #[inline(never)]
    pub fn f_134bec651ac3_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = 117i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l7)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                            l10 = s_i32_0;
                            l11 = 102i64;
                            l12 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            l14 = l13;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l15, 16u32, l14)?;
                            s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, s_i32_1, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 16u32)?;
                            l16 = s_i32_0;
                            l17 = 108i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                            ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l21, 16u32, l20)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, s_i32_1, host)?;
                        }
                    }
                }
            }
        }
    }
    l22 = s_i32_0;
    l23 = l22;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l23;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_134bec651ac3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_134bec651ac3_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_587b8ce74919(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l3, 16u32, l2)?;
    l4 = l3;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_2045b80cdba1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l4 = s_i32_0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 4i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l7)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_38881f8545a1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    l4 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l3;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_38881f8545a1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_38881f8545a1_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_87ade5bad1e2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l6, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l3, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l6, 1i64, host)?;
            l6 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_c80f0c9f4aff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l9)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l16 = s_i32_0;
            s_i32_0 = l16;
        } else {
            s_i32_0 = l2;
        }
    }
    l17 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_cfebf1ec7ebd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store8(vm, 0, l8, 1u32, l7)?;
            s_i32_0 = l8;
        } else {
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store8(vm, 0, l11, 1u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 1u32)?;
            l13 = s_i32_0;
            s_i32_0 = l13;
        } else {
            s_i32_0 = l2;
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_b3696505904c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 1i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_and(l7, 255i32), host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                        l9 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l9, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l8, 8u32)?;
                        l10 = s_i32_0;
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_eed5d39f6ecb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ne(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    l5 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                break 'blk_2;
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, l8, host)?;
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_3;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l5, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l12);
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l13 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_ad234cae205c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ne(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    l5 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l5, 0i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l1, l5, 0i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l6 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l6);
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l7 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_db645786c741(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_cd04fd23b282(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    l5 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_e23bb380a6b7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_7a91a463d4c6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l5, 16u32, 48i32)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    l7 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 40i64, host)?;
    l8 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l11, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l12 = 10i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = l16;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 8u32)?;
                    l17 = s_i32_0;
                    l18 = 0i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 1u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_and(ops::i32_add(48i32, l23), 255i32);
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 2u32)?;
                    l24 = s_i32_0;
                    s_i32_0 = 48i32;
                }
            }
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l8, l25, host)?;
            l26 = 10i64;
            l27 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_1;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l7, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 8u32)?;
                    l31 = s_i32_0;
                    l32 = 0i64;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = l34;
                }
            }
            l7 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l37 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l37, 0i64)) != 0 {
                break 'blk_7;
            }
            l37 = ops::i64_sub(l37, 1i64);
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l35, l37, 48i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l36, s_i32_1, host)?;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l36, host)?;
    l38 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_c1d1f3f34f9d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 3342336i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 24i64, host)?;
            l6 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, 108i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    l8 = 2228224i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 10i64, host)?;
            l11 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, 102i32, host)?;
            l12 = 2228224i64;
            l13 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_2;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
            l15 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l18, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l19 = 1114112i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l21, host)?;
            l22 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l22;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 12i64, host)?;
    l23 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, 117i32, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l23, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l23, host)?;
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
    }

    #[inline(never)]
    pub fn f_c1d1f3f34f9d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c1d1f3f34f9d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dada9c9b0c26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = -3750763034362895579i64;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_mul(ops::i64_xor(l2, ops::i64_extend_i32_u(s_i32_1)), 1099511628211i64);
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
                s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, s_i32_1, host)?;
                l2 = ops::i64_mul(ops::i64_xor(l2, s_i64_1), 1099511628211i64);
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = l2;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_f610a02547cc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = ops::i64_and(s_i64_0, 63i64);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_a706929eb508(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_be44db7a9a93_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l4 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = l13;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    l16 = l15;
    l17 = l1;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l16;
    let __t1 = l17;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_be44db7a9a93(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_be44db7a9a93_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_196f89d3dd73(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    l4 = l0;
    l5 = l3;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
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
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l18, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 64i64, host)?;
    l19 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, l0, host)?;
    l20 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l18, host)?;
    l21 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l19, l20, l21, host)?;
            l22 = 1i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
            ops::i32_store8(vm, 0, l24, 1u32, l23)?;
            s_i32_0 = l24;
        } else {
            l25 = 0i32;
            l26 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l25)?;
            ops::i32_store8(vm, 0, l27, 1u32, l26)?;
            s_i32_0 = l27;
        }
    }
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 1u32)?;
            l29 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l19, host)?;
    l30 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_96fd90c2bc60_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    l4 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l4;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_96fd90c2bc60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_96fd90c2bc60_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e1088f2ddcca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_6678894ce4fa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l4, 0i32, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 65i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 90i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 97i32, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 122i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 95i32, host)?;
                        }
                    }
                }
            }
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, 48i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, 57i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l7 = s_i32_0;
            'blk_9: {
                if ops::i64_eq(l4, 0i64) != 0 {
                    'blk_10: {
                        if ops::i32_eqz(l6) != 0 {
                            l8 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l8);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eqz(l6) != 0 {
                            s_i32_0 = ops::i32_eqz(l7);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l9 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l9);
                        } else {
                        }
                    }
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l10 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_73eb0b7207e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                l8 = s_i32_0;
                l9 = 127i64;
                l10 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l11 = s_i32_1;
                ops::i64_store(vm, 0, l11, 0u32, l9)?;
                ops::i64_store(vm, 0, l11, 8u32, l10)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l11, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l12 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l13 = s_i32_0;
                        ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                        ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                        l14 = l13;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l15 = s_i32_0;
                        ops::i32_store8(vm, 0, l15, 0u32, l12)?;
                        ops::i32_store(vm, 0, l15, 4u32, l14)?;
                        l16 = l15;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l16);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 1u32)?;
                        l18 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l18, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l17, 2u32)?;
                        l19 = s_i32_0;
                        l20 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l21 = s_i32_0;
                        ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                        ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                        l22 = l21;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l23 = s_i32_0;
                        ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                        ops::i32_store(vm, 0, l23, 4u32, l22)?;
                        l24 = l23;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l24);
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l25 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l25)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    l28 = l27;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_d6dccb767068(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l3 = s_i32_0;
    l4 = 1114664i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l6, host)?;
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
                l12 = 1114367i64;
                l13 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l14 = s_i32_1;
                ops::i64_store(vm, 0, l14, 0u32, l12)?;
                ops::i64_store(vm, 0, l14, 8u32, l13)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l14, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l15 = 1114665i64;
                        l16 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l17 = s_i32_1;
                        ops::i64_store(vm, 0, l17, 0u32, l15)?;
                        ops::i64_store(vm, 0, l17, 8u32, l16)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l17, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l18 = 1114367i64;
                        l19 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l20 = s_i32_1;
                        ops::i64_store(vm, 0, l20, 0u32, l18)?;
                        ops::i64_store(vm, 0, l20, 8u32, l19)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l20, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l11, host)?;
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l21 = 1114665i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l23, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_862adaffa1c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l2 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, l2)?;
    ops::i32_store(vm, 0, l6, 4u32, l4)?;
    ops::i32_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_92c7f4d59ec7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    l6 = 1114664i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_cf73a91c8978(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l2, 247i32);
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_0e5b68203f91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 249i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l2, 250i32);
        }
    }
    l3 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_5c1fc1d3a7c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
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
            l9 = 0i32;
            'blk_3: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l9 = 248i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l9 = 251i32;
                        } else {
                            l10 = l4;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l10);
                        }
                    }
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            l11 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                        break 'blk_7;
                    }
                    l12 = 1114112i64;
                    l13 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l14 = s_i32_2;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l14, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l15 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l15, 255i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l15, 2239i32);
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l16 = ops::i64_add(l4, 1i64);
                            'blk_11: {
                                if ops::i32_eq(l15, 2239i32) != 0 {
                                    'blk_12: {
                                        if ops::i64_lt_u(l16, l3) != 0 {
                                            l17 = 1114112i64;
                                            l18 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l19 = s_i32_2;
                                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l19, host)?;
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
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l4 = ops::i64_add(l4, 3i64);
                                } else {
                                    l4 = ops::i64_add(l4, 2i64);
                                }
                            }
                            'blk_14: {
                                if ops::i64_gt_u(l4, l3) != 0 {
                                    l4 = l3;
                                } else {
                                }
                            }
                        } else {
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l15, l9) != 0 {
                                    l11 = 1i32;
                                    break 'blk_7;
                                } else {
                                }
                            }
                        }
                    }
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            'blk_16: {
                if ops::i32_eqz(l11) != 0 {
                    l20 = l4;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l20);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l21 = l4;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_653f8e493d5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l2 = s_i64_0;
    l3 = l0;
    l4 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l4, l5) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i64_le_u(l5, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, l5, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        } else {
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
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_84700a2e8e7e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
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
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                l8 = s_i32_0;
                l9 = 127i64;
                l10 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l11 = s_i32_1;
                ops::i64_store(vm, 0, l11, 0u32, l9)?;
                ops::i64_store(vm, 0, l11, 8u32, l10)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l11, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l12 = 0i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l12);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                l13 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l13, 1u32)?;
                        l14 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l14, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l13, 2u32)?;
                        l15 = s_i32_0;
                        l16 = 0i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l16);
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l17 = s_i32_0;
    l18 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l18, l19)) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l17, l18, 0i32, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, 32i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, 9i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, 10i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l20, 13i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l18 = ops::i64_add(l18, 1i64);
                } else {
                    break 'blk_6;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l19, l18)) != 0 {
                break 'blk_12;
            }
            l21 = ops::i64_sub(l19, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l17, l21, 0i32, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l22, 32i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l22, 9i32, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l22, 10i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l22, 13i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l19 = l21;
                } else {
                    break 'blk_12;
                }
            }
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l23 = l17;
    l24 = l18;
    l25 = l19;
    'blk_18: {
        if ops::i64_le_u(l24, l25) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = ops::i64_le_u(l25, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l26 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l23, l24, l25, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l26)?;
            ops::i32_store(vm, 0, l28, 4u32, l27)?;
            s_i32_0 = l28;
        } else {
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
            l34 = s_i32_0;
            s_i32_0 = l34;
        } else {
            l35 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l35);
        }
    }
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
    l37 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l38, 16u32, 8319381534359373358i64)?;
    ops::i32_store8(vm, 0, l38, 24u32, 58i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l40, 16u32, 4211838038318411590i64)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l42, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l42, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l42, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l42, 19u32, 109i32)?;
    ops::i32_store8(vm, 0, l42, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l42, 21u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 22u32, 95i32)?;
    l43 = l42;
    l44 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
    'blk_21: {
        if ops::i64_ge_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l45 = l36;
            l46 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l47 = ops::i64_extend_i32_u(s_i32_0);
            'blk_22: {
                if ops::i64_le_u(l46, l47) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l45, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l47, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    l48 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l45, l46, l47, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                    s_i32_0 = l50;
                } else {
                    l51 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l51)?;
                    ops::i32_store(vm, 0, l54, 4u32, l53)?;
                    s_i32_0 = l54;
                }
            }
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
                    l56 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l56, l39, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l57 = s_i32_0;
            'blk_25: {
                if l57 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l44 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_26: {
        if ops::i64_eq(l44, 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
            s_i32_0 = ops::i64_ge_u(l37, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            l58 = l36;
            l59 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
            l60 = ops::i64_extend_i32_u(s_i32_0);
            'blk_28: {
                if ops::i64_le_u(l59, l60) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l58, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l60, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    l61 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l58, l59, l60, host)?;
                    l62 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                    s_i32_0 = l63;
                } else {
                    l64 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l64)?;
                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                    s_i32_0 = l67;
                }
            }
            l68 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                    l69 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l69, l41, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l70 = s_i32_0;
            'blk_31: {
                if l70 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l44 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    'blk_32: {
        if ops::i64_eq(l44, 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
            s_i32_0 = ops::i64_ge_u(l37, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_33: {
        if s_i32_0 != 0 {
            l71 = l36;
            l72 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
            l73 = ops::i64_extend_i32_u(s_i32_0);
            'blk_34: {
                if ops::i64_le_u(l72, l73) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l71, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l73, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    l74 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l71, l72, l73, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store8(vm, 0, l76, 0u32, l74)?;
                    ops::i32_store(vm, 0, l76, 4u32, l75)?;
                    s_i32_0 = l76;
                } else {
                    l77 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    l79 = l78;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l77)?;
                    ops::i32_store(vm, 0, l80, 4u32, l79)?;
                    s_i32_0 = l80;
                }
            }
            l81 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l81, 0u32)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                    l82 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l82, l43, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l83 = s_i32_0;
            'blk_37: {
                if l83 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l44 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
    l84 = s_i32_0;
    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
    ops::i32_store(vm, 0, l84, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l84, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l84, 16u32, 8245922088697819764i64)?;
    ops::i32_store8(vm, 0, l84, 24u32, 109i32)?;
    ops::i32_store8(vm, 0, l84, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l84, 26u32, 116i32)?;
    ops::i32_store8(vm, 0, l84, 27u32, 105i32)?;
    ops::i32_store8(vm, 0, l84, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l84, 29u32, 110i32)?;
    l85 = l84;
    s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
    'blk_38: {
        if ops::i64_ne(ops::i64_sub(l37, l44), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l86 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l86);
        } else {
        }
    }
    l87 = 0i64;
    'blk_39: {
        'blk_40: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l85, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_39;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l36, ops::i64_add(l44, l87), 0i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l85, l87, 0i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            'blk_41: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l88 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l88);
                } else {
                }
            }
            l87 = ops::i64_add(l87, 1i64);
            continue 'blk_40;
            break 'blk_40;
        }
    }
    l89 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l89);
    }

    #[inline(never)]
    pub fn f_6cd958f5a37a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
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
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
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
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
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
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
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
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l10, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l10, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l10, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l10, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l10, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l10, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l10, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7596482257006520690i64)?;
            ops::i32_store8(vm, 0, l11, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l11, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l11, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l11, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l11, 28u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l11, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 7954884667833999648i64)?;
            ops::i32_store8(vm, 0, l12, 24u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l9)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l18, host)?;
    l19 = 1114372i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l21, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l28, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l28, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l22)?;
            ops::i32_store(vm, 0, l30, 4u32, l27)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l31);
        } else {
        }
    }
    l32 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l3) != 0 {
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l32, l35, host)?;
            l36 = 1114374i64;
            l37 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_1;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l38, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    vm.deduct_1(host)?;
                    l40 = 1114376i64;
                    l41 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_1;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l42, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l43 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    l45 = l44;
                    l46 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l45)?;
                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l49, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l49, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l49, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l49, 40u32, 7809649008907480096i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l50 = s_i32_1;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l50, 24u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l49, l50, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l43)?;
                    ops::i32_store(vm, 0, l52, 4u32, l48)?;
                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l53);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l54 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
            l55 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
            l56 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l61 = s_i32_0;
            ops::i32_store(vm, 0, l61, 0u32, l54)?;
            ops::i32_store(vm, 0, l61, 4u32, l58)?;
            ops::i32_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l62);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l63 = s_i32_0;
    l64 = l32;
    l65 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l64, l3)) != 0 {
                break 'blk_7;
            }
            l66 = 1114112i64;
            l67 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_2;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l64, l68, host)?;
            l69 = s_i32_0;
            l70 = 1114373i64;
            l71 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l72 = s_i32_1;
            ops::i64_store(vm, 0, l72, 0u32, l70)?;
            ops::i64_store(vm, 0, l72, 8u32, l71)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l64 = ops::i64_add(l64, 1i64);
                    l65 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l73 = 1116351i64;
            l74 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l75 = s_i32_1;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l75, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l76 = ops::i64_add(l64, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l76, l3) != 0 {
                            l77 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                            l79 = l78;
                            l80 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l79)?;
                            ops::i64_store(vm, 0, l81, 8u32, l80)?;
                            l82 = l81;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l83, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l83, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l83, 32u32, 8462580829199294752i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l84 = s_i32_1;
                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                            ops::i32_store(vm, 0, l84, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l84, 16u32, 6566369654500324463i64)?;
                            ops::i32_store8(vm, 0, l84, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l84, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l84, 26u32, 114i32)?;
                            ops::i32_store8(vm, 0, l84, 27u32, 105i32)?;
                            ops::i32_store8(vm, 0, l84, 28u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l83, l84, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                            l85 = s_i32_1;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 10i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 10i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l85, 16u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l85, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l85, 25u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l85, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l86 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store(vm, 0, l87, 0u32, l77)?;
                            ops::i32_store(vm, 0, l87, 4u32, l82)?;
                            ops::i32_store(vm, 0, l87, 8u32, l86)?;
                            l88 = l87;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l88);
                        } else {
                        }
                    }
                    l89 = 1114112i64;
                    l90 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l91 = s_i32_2;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l76, l91, host)?;
                    l92 = s_i32_0;
                    l93 = 1114367i64;
                    l94 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l95 = s_i32_1;
                    ops::i64_store(vm, 0, l95, 0u32, l93)?;
                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l92, l95, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            vm.deduct_1(host)?;
                            l96 = ops::i64_add(l64, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l96, l3) != 0 {
                                    l97 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l98 = s_i32_0;
                                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                                    ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                                    l99 = l98;
                                    l100 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store(vm, 0, l101, 0u32, l99)?;
                                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                    l102 = l101;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l103, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l103, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l104 = s_i32_1;
                                    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                    ops::i32_store(vm, 0, l104, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l104, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l104, 16u32, 6998705354278400869i64)?;
                                    ops::i32_store8(vm, 0, l104, 24u32, 102i32)?;
                                    ops::i32_store8(vm, 0, l104, 25u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l104, 26u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l104, 27u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l104, 28u32, 32i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l103, l104, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l105 = s_i32_1;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l105, 16u32, 2321943373568566084i64)?;
                                    ops::i64_store(vm, 0, l105, 24u32, 7598263560126361193i64)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
                                    l106 = s_i32_2;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 11i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 11i32)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l106, 16u32, 7310584008249534318i64)?;
                                    ops::i32_store8(vm, 0, l106, 24u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l106, 25u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l106, 26u32, 108i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l105, l106, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l107 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store(vm, 0, l108, 0u32, l97)?;
                                    ops::i32_store(vm, 0, l108, 4u32, l102)?;
                                    ops::i32_store(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l109);
                                } else {
                                }
                            }
                            l110 = 1114112i64;
                            l111 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l112 = s_i32_3;
                            ops::i64_store(vm, 0, l112, 0u32, l110)?;
                            ops::i64_store(vm, 0, l112, 8u32, l111)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l96, l112, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, s_i32_1, host)?;
                            l64 = ops::i64_add(l96, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, l92, host)?;
                            vm.deduct_1(host)?;
                            l64 = ops::i64_add(l76, 1i64);
                        }
                    }
                } else {
                    l113 = 1114367i64;
                    l114 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l115 = s_i32_1;
                    ops::i64_store(vm, 0, l115, 0u32, l113)?;
                    ops::i64_store(vm, 0, l115, 8u32, l114)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l69, l115, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l116 = ops::i64_add(l64, 1i64);
                            'blk_15: {
                                if ops::i64_ge_u(l116, l3) != 0 {
                                    l117 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l118 = s_i32_0;
                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                    l119 = l118;
                                    l120 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store(vm, 0, l121, 0u32, l119)?;
                                    ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                                    ops::i32_store(vm, 0, l123, 4u32, 24i32)?;
                                    ops::i32_store(vm, 0, l123, 8u32, 24i32)?;
                                    ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l123, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l123, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l123, 32u32, 7575166106581824357i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l124 = s_i32_1;
                                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                                    ops::i32_store(vm, 0, l124, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l124, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l124, 16u32, 7956016061203816558i64)?;
                                    ops::i32_store8(vm, 0, l124, 24u32, 103i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l123, l124, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l125 = s_i32_1;
                                    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
                                    ops::i32_store(vm, 0, l125, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l125, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l125, 16u32, 7021786319683330141i64)?;
                                    ops::i32_store8(vm, 0, l125, 24u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l125, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l126 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l127 = s_i32_0;
                                    ops::i32_store(vm, 0, l127, 0u32, l117)?;
                                    ops::i32_store(vm, 0, l127, 4u32, l122)?;
                                    ops::i32_store(vm, 0, l127, 8u32, l126)?;
                                    l128 = l127;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l128);
                                } else {
                                }
                            }
                            l129 = 1114112i64;
                            l130 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l131 = s_i32_3;
                            ops::i64_store(vm, 0, l131, 0u32, l129)?;
                            ops::i64_store(vm, 0, l131, 8u32, l130)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l116, l131, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, s_i32_1, host)?;
                            l64 = ops::i64_add(l116, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l63, l69, host)?;
                            l64 = ops::i64_add(l64, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    vm.deduct_1(host)?;
    'blk_16: {
        if ops::i32_eqz(l65) != 0 {
            l132 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l133 = s_i32_0;
            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
            l134 = l133;
            l135 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, l134)?;
            ops::i64_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l138, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l138, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l138, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l138, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l138, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l138, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l138, host)?;
            l139 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, l132)?;
            ops::i32_store(vm, 0, l140, 4u32, l137)?;
            ops::i32_store(vm, 0, l140, 8u32, l139)?;
            l141 = l140;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l141);
        } else {
        }
    }
    l142 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l63, host)?;
    l143 = s_i32_0;
    l144 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
    l148 = l147;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l149 = s_i32_0;
    ops::i32_store(vm, 0, l149, 0u32, l142)?;
    ops::i32_store(vm, 0, l149, 4u32, l146)?;
    ops::i32_store(vm, 0, l149, 8u32, l148)?;
    l150 = l149;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l150);
    }

    #[inline(never)]
    pub fn f_faebe3f3a54b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 2i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l8, l2)) != 0 {
                break 'blk_3;
            }
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l12 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l12, 255i32) != 0 {
                    l8 = ops::i64_add(l8, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l8, l2) != 0 {
                            l13 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l13);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l12, 261i32) != 0 {
                            l14 = ops::i64_eq(ops::i64_add(l8, 1i64), l2);
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l14);
                        } else {
                            l8 = ops::i64_add(l8, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l15 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_4858055100c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l2);
        } else {
        }
    }
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l7, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                'blk_5: {
                    if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l8 = 0i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l8);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l9 = 0i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l9);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l10 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_71640988240d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 5i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 260i32) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 262i32) != 0 {
            l11 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 2i64, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, 280i32) != 0 {
            l15 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l16, l2)) != 0 {
                break 'blk_5;
            }
            l17 = 1114112i64;
            l18 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_2;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l16, l19, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l20 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l20, 255i32) != 0 {
                    l16 = ops::i64_add(l16, 2i64);
                    'blk_8: {
                        if ops::i64_gt_u(l16, l2) != 0 {
                            l21 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l21);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l20, 261i32) != 0 {
                    l22 = ops::i64_eq(ops::i64_add(l16, 1i64), l2);
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l22);
                } else {
                }
            }
            l16 = ops::i64_add(l16, 1i64);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l23 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_7bc0cb8e01be_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = 0i32;
        }
    }
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
    }

    #[inline(never)]
    pub fn f_7bc0cb8e01be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7bc0cb8e01be_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bc99412dec68_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_eq(l2, s_i32_1) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    l4 = l2;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l4;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_bc99412dec68(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bc99412dec68_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9f9d3cf839e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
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
    let mut l75: i32 = 0i32;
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
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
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
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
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
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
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
            l4 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l4)?;
            ops::i32_store(vm, 0, l14, 4u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114112i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l18, host)?;
    l19 = 1114753i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l21, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l22)?;
            ops::i32_store(vm, 0, l32, 4u32, l29)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l33);
        } else {
        }
    }
    l34 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l34, l3) != 0 {
            l35 = 2i32;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i64_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            l40 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, l39)?;
            ops::i64_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l43, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l43, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l43, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l43, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l43, 48u32, 8387498147775930738i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l44 = s_i32_1;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l44, 16u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l44, 24u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l43, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l35)?;
            ops::i32_store(vm, 0, l46, 4u32, l42)?;
            ops::i32_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l47);
        } else {
        }
    }
    l48 = 1114112i64;
    l49 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l50 = s_i32_2;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l34, l50, host)?;
    l51 = s_i32_0;
    l53 = 0i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l52 = l55;
    l56 = ops::i64_add(l34, 1i64);
    l57 = 1114367i64;
    l58 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l59, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l60 = 1116351i64;
            l61 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_1;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l62, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l63 = ops::i64_add(l34, 1i64);
            'blk_6: {
                if ops::i64_ge_u(l63, l3) != 0 {
                    l64 = 2i32;
                    l65 = 0i64;
                    vm.deduct_1(host)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l72, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l72, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l72, 32u32, 2336646327311561327i64)?;
                    ops::i32_store8(vm, 0, l72, 40u32, 113i32)?;
                    ops::i32_store8(vm, 0, l72, 41u32, 117i32)?;
                    ops::i32_store8(vm, 0, l72, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l72, 43u32, 116i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l73 = s_i32_1;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l73, 16u32, 2333783937990074469i64)?;
                    ops::i32_store8(vm, 0, l73, 24u32, 54i32)?;
                    ops::i32_store8(vm, 0, l73, 25u32, 52i32)?;
                    ops::i32_store8(vm, 0, l73, 26u32, 49i32)?;
                    ops::i32_store8(vm, 0, l73, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l73, 28u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l72, l73, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l74 = s_i32_1;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l74, 16u32, 8242558622331006569i64)?;
                    ops::i32_store8(vm, 0, l74, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l74, 25u32, 112i32)?;
                    ops::i32_store8(vm, 0, l74, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l74, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l74, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l74, 29u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l74, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l76 = s_i32_0;
                    ops::i32_store(vm, 0, l76, 0u32, l64)?;
                    ops::i32_store(vm, 0, l76, 4u32, l71)?;
                    ops::i32_store(vm, 0, l76, 8u32, l75)?;
                    l77 = l76;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l77);
                } else {
                }
            }
            l78 = 1114112i64;
            vm.deduct_1(host)?;
            l79 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l80 = s_i32_2;
            ops::i64_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l63, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l52 = s_i32_0;
            l56 = ops::i64_add(l63, 1i64);
        } else {
            l81 = 1114315i64;
            l82 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l83 = s_i32_1;
            ops::i64_store(vm, 0, l83, 0u32, l81)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l83, 8u32, l82)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l83, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l84 = 1114728i64;
                    l85 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_1;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l51, l86, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l87 = 2i32;
                    l88 = 0i64;
                    l89 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    l91 = l90;
                    l92 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l91)?;
                    ops::i64_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l95 = s_i32_0;
                    ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                    ops::i32_store(vm, 0, l95, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l95, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l95, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l95, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l95, 32u32, 8386033933479714916i64)?;
                    ops::i32_store8(vm, 0, l95, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l95, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l95, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l95, 43u32, 99i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l96 = s_i32_1;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l96, 16u32, 7575175955110392864i64)?;
                    ops::i32_store8(vm, 0, l96, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l96, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l96, 26u32, 68i32)?;
                    ops::i32_store8(vm, 0, l96, 27u32, 99i32)?;
                    ops::i32_store8(vm, 0, l96, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l95, l96, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
                    l97 = s_i32_1;
                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                    ops::i32_store(vm, 0, l97, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l97, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l97, 16u32, 6876549611338675254i64)?;
                    ops::i64_store(vm, 0, l97, 24u32, 8390322045806929252i64)?;
                    ops::i32_store8(vm, 0, l97, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l97, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l97, 34u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l97, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, l87)?;
                    ops::i32_store(vm, 0, l99, 4u32, l94)?;
                    ops::i32_store(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l100);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l51, host)?;
            l52 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l52, host)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l101 = 2i32;
            l102 = 0i64;
            l103 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i64_store(vm, 0, l104, 0u32, l102)?;
            ops::i64_store(vm, 0, l104, 8u32, l103)?;
            l105 = l104;
            l106 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, l105)?;
            ops::i64_store(vm, 0, l107, 8u32, l106)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l109, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l109, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l109, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l109, 40u32, 8389754633415958644i64)?;
            ops::i32_store8(vm, 0, l109, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l109, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l109, 50u32, 111i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l109, 51u32, 100i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l110 = s_i32_1;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l110, 16u32, 2336920843957379173i64)?;
            ops::i32_store8(vm, 0, l110, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l110, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l110, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l110, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l110, 28u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l109, l110, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l111 = s_i32_1;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l111, 16u32, 7306069423321784369i64)?;
            ops::i64_store(vm, 0, l111, 24u32, 8028075836918883187i64)?;
            ops::i32_store8(vm, 0, l111, 32u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l111, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l112 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l101)?;
            ops::i32_store(vm, 0, l113, 4u32, l108)?;
            ops::i32_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l114);
        } else {
        }
    }
    l115 = 0i32;
    l116 = l52;
    l117 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i32_store(vm, 0, l118, 0u32, l116)?;
    ops::i64_store(vm, 0, l118, 8u32, l117)?;
    l119 = l118;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l120 = s_i32_0;
    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
    l121 = l120;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l122 = s_i32_0;
    ops::i32_store(vm, 0, l122, 0u32, l115)?;
    ops::i32_store(vm, 0, l122, 4u32, l119)?;
    ops::i32_store(vm, 0, l122, 8u32, l121)?;
    l123 = l122;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_624f4c68ca6c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l7;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_624f4c68ca6c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_624f4c68ca6c_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d92de55d0306(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l2, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l7 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l7, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l7, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l7, 2203i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l7, 2240i32);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l7, 2217i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_7: {
                if ops::i32_eq(l7, 2223i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2224i32);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_eq(l7, 2230i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_10: {
                if ops::i32_eq(l7, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l7, 2200i32);
                }
            }
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_fd08228614ed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                l7 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                'blk_4: {
                    if ops::i32_ne(l7, s_i32_1) != 0 {
                        'blk_5: {
                            if ops::i32_ge_u(l7, 647i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l7, 1928i32);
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
                        l8 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_6d460a63d59d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l20: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = ops::i64_add(l1, 1i64);
    l7 = 1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l9 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(l8, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(l9, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    'blk_5: {
                        if ops::i64_lt_u(l6, l5) != 0 {
                            s_i32_0 = ops::i64_gt_u(l7, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l12, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l13 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eq(l13, 255i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l13, 2239i32);
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 2i64);
                            'blk_8: {
                                if ops::i64_gt_u(l6, l5) != 0 {
                                    l6 = l5;
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_9: {
                        if ops::i32_eq(l13, l8) != 0 {
                            l7 = ops::i64_add(l7, 1i64);
                        } else {
                            'blk_10: {
                                if ops::i32_eq(l13, l9) != 0 {
                                    l7 = ops::i64_sub(l7, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l14 = l6;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l14);
        } else {
        }
    }
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            'blk_13: {
                if ops::i64_lt_u(l6, l5) != 0 {
                    s_i32_0 = ops::i64_gt_u(l7, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_11;
            }
            l15 = 1114112i64;
            l16 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_2;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l6, l17, host)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l18, host)?;
            l19 = s_i32_0;
            'blk_14: {
                if ops::i32_eq(l19, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l19, 2239i32);
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                    'blk_16: {
                        if ops::i64_gt_u(l6, l5) != 0 {
                            l6 = l5;
                        } else {
                        }
                    }
                    continue 'blk_12;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l2, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l7 = ops::i64_add(l7, 1i64);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l18, l3, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l7 = ops::i64_sub(l7, 1i64);
                        } else {
                        }
                    }
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    l20 = l6;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_dc04a807032e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 4i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 559i32) != 0 {
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l2, 2i64), l12, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 560i32) != 0 {
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_sub(l2, 1i64), l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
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
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_88f44cf4167e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l9, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_10;
                            }
                            l10 = 1114112i64;
                            l11 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l12 = s_i32_2;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l12, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                    break 'blk_10;
                                } else {
                                }
                            }
                            l3 = ops::i64_add(l3, 1i64);
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l9, 270i32) != 0 {
                    l13 = 1114382i64;
                    l14 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_2;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = 1114383i64;
                    l17 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_3;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l15, l18, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l9, 260i32) != 0 {
                    l19 = 1114372i64;
                    l20 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_2;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = 1114373i64;
                    l23 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_3;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l21, l24, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_15: {
                if ops::i32_ne(l9, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l25 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l25);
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
            l26 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_17: {
                if ops::i32_ne(l26, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l4, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l27 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l27);
                } else {
                }
            }
            l4 = 0i32;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l28 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l28);
    }

    #[inline(never)]
    pub fn f_d9c9f8270b7d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l2, 16i64) != 0 {
            l3 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l3);
        } else {
        }
    }
    l4 = l0;
    l5 = 0i64;
    l6 = 8i64;
    'blk_2: {
        if ops::i64_le_u(l5, l6) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = ops::i64_le_u(l6, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l4, l5, l6, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        } else {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l16 = s_i32_1;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l16, 16u32, -5798225140317777676i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, l16, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l17 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l17) != 0 {
            l18 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = l0;
    l20 = ops::i64_sub(l2, 8i64);
    l21 = l2;
    'blk_6: {
        if ops::i64_le_u(l20, l21) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
            s_i32_0 = ops::i64_le_u(l21, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l22 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l19, l20, l21, host)?;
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
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l30 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l31 = s_i32_1;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l31, 16u32, -8602278857622908684i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l30, l31, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l32 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l32);
    }

}
