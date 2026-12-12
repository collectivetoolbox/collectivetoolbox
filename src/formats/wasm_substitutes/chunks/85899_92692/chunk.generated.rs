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

//! Generated native Rust WebAssembly substitute chunk `85899_92692`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_8a53d047d87b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_or(ops::i32_or(ops::i32_or(ops::i32_eq(l0, 1116629i32), ops::i32_eq(l0, 1116636i32)), ops::i32_or(ops::i32_eq(l0, 1116644i32), ops::i32_eq(l0, 1116655i32))), ops::i32_or(ops::i32_and(ops::i32_ge_u(l0, 1116641i32), ops::i32_le_u(l0, 1116643i32)), ops::i32_or(ops::i32_eq(l0, 1116697i32), ops::i32_eq(l0, 1116728i32))));
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_4a4290f34e37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l2, 1i32) != 0 {
            return Ok(2i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l2, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_3: {
        if ops::i32_eq(l2, 3i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, 3i32, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l2, 4i32) != 0 {
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_5: {
        if ops::i32_eq(l2, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            'blk_6: {
                if ops::i32_eqz(l5) != 0 {
                    return Ok(8i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_shl(l5, 2i32), host)?;
            l7 = s_i32_0;
            l6 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_7;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l7, ops::i32_shl(l6, 2i32)), 0u32, l8)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l7, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_10: {
        if ops::i32_eq(l2, 6i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_11;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_13: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l3, s_i32_1, s_i32_2, host)?;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l3, s_i32_1, s_i32_2, host)?;
                }
            }
            l9 = s_i32_0;
            'blk_15: {
                if ops::i32_lt_s(l9, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_16: {
        if ops::i32_eq(l2, 7i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l10 = s_i32_0;
            'blk_17: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 9usize, l10, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_19: {
                if ops::i32_ge_u(l13, l5) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 20u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_shl(l13, 4i32)), 12u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_20: {
        if ops::i32_eq(l2, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l10 = s_i32_0;
            'blk_21: {
                if ops::i32_eq(l10, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            return Ok(l10);
        }
    }
    'blk_23: {
        if ops::i32_eq(l2, 9i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_24: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 9i32, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_25: {
        if ops::i32_eq(l2, 10i32) != 0 {
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                    l15 = ops::i32_add(1i32, s_i32_1);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            'blk_27: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i32_1, s_i32_2, host)?;
                    l14 = s_i32_0;
                    'blk_28: {
                        if l14 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l14, 16u32)?;
                            'blk_29: {
                                if ops::i32_and(l15, ops::i32_ne(ops::i32_sub(l15, 1i32), s_i32_2)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l14, 16u32)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, l15, s_i32_2, s_i32_3, s_i32_4, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 28u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_30: {
        if ops::i32_eq(l2, 11i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            'blk_31: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_32: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                }
            }
            return Ok(0i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_33: {
        if ops::i32_or(ops::i32_eq(l2, 12i32), ops::i32_eq(l2, 13i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_34: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            return Ok(0i32);
        }
    }
    'blk_35: {
        if ops::i32_or(ops::i32_eq(l2, 14i32), ops::i32_eq(l2, 24i32)) != 0 {
            return Ok(0i32);
        }
    }
    'blk_36: {
        if ops::i32_or(ops::i32_eq(l2, 18i32), ops::i32_eq(l2, 19i32)) != 0 {
            return Ok(0i32);
        }
    }
    'blk_37: {
        if ops::i32_or(ops::i32_or(ops::i32_eq(l2, 20i32), ops::i32_eq(l2, 21i32)), ops::i32_or(ops::i32_eq(l2, 22i32), ops::i32_eq(l2, 23i32))) != 0 {
            return Ok(1i32);
        }
    }
    'blk_38: {
        if ops::i32_eq(l2, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, ops::i32_add(4i32, ops::i32_shl(l5, 2i32)), host)?;
            l7 = s_i32_0;
            l6 = 0i32;
            'blk_39: {
                'blk_40: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_39;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    'blk_41: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    ops::i32_store(vm, 0, ops::i32_add(l7, ops::i32_shl(l6, 2i32)), 0u32, l8)?;
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_40;
                    break 'blk_40;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, l0, s_i32_1, s_i32_2, host)?;
                    l17 = s_i32_0;
                    'blk_43: {
                        if l17 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l17, 16u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 13usize, l18, l5, l7, host)?;
                            'blk_44: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l3, s_i32_1, s_i32_2, s_i32_3, l5, l7, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 32u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_45: {
        if ops::i32_eq(l2, 16i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l5 = s_i32_0;
            'blk_46: {
                if ops::i32_eqz(l5) != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l21)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
            ops::i32_store(vm, 0, l20, 4u32, s_i32_1)?;
            l6 = 0i32;
            'blk_47: {
                'blk_48: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_47;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    'blk_49: {
                        if ops::i32_eq(s_i32_0, 14i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                            l18 = s_i32_0;
                            s_i32_2 = ops::i32_load(vm, 0, l18, 12u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                            ops::i32_store(vm, 0, l18, 32u32, s_i32_1)?;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 24u32)?;
                            l11 = s_i32_0;
                            l13 = 0i32;
                            'blk_50: {
                                'blk_51: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_50;
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l13, host)?;
                                    l14 = s_i32_0;
                                    s_i32_2 = ops::i32_load(vm, 0, l14, 0u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                                    ops::i32_store(vm, 0, l14, 12u32, s_i32_1)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_51;
                                    break 'blk_51;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l17 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 16u32)?;
                            ops::i32_store(vm, 0, l17, 0u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 20u32)?;
                            ops::i32_store(vm, 0, l17, 4u32, s_i32_1)?;
                            ops::i32_store(vm, 0, l17, 16u32, l18)?;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, s_i32_0, l17, host)?;
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_48;
                    break 'blk_48;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l19, l20, host)?;
            l8 = 0i32;
            l6 = 0i32;
            'blk_52: {
                'blk_53: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_52;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l6, host)?;
                    l22 = s_i32_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, l22, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                    'blk_54: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                            l14 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 8u32)?;
                            ops::i32_store(vm, 0, l14, 0u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 12u32)?;
                            ops::i32_store(vm, 0, l14, 4u32, s_i32_1)?;
                            s_i32_2 = ops::i32_load(vm, 0, l22, 4u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_2, host)?;
                            ops::i32_store(vm, 0, l14, 16u32, s_i32_1)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l21, l14, host)?;
                        }
                    }
                    'blk_55: {
                        if ops::i32_eq(l8, 1i32) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                            ops::i32_store(vm, 0, l19, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_53;
                    break 'blk_53;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
            ops::i32_store(vm, 0, l19, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            return Ok(l8);
        }
    }
    'blk_56: {
        if ops::i32_eq(l2, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_57: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l25 = s_i32_0;
            'blk_58: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(l25);
                }
            }
            'blk_59: {
                if ops::i32_eq(l25, 1i32) != 0 {
                    return Ok(l24);
                }
            }
            'blk_60: {
                if ops::i32_ne(l24, l25) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Ok(l24);
        }
    }
    'blk_61: {
        if ops::i32_eq(l2, 25i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_62: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_63: {
                if ops::i32_eq(l23, 1116644i32) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_64: {
                if ops::i32_and(ops::i32_ge_u(l23, 1116641i32), ops::i32_le_u(l23, 1116643i32)) != 0 {
                    return Ok(5i32);
                }
            }
            'blk_65: {
                if ops::i32_eq(l23, 1116655i32) != 0 {
                    return Ok(7i32);
                }
            }
            'blk_66: {
                if ops::i32_eq(l23, 1116697i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
                    vm.deduct_1(host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_67: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 8i32, s_i32_1, host)?;
                    return Ok(s_i32_0);
                }
            }
            vm.deduct_1(host)?;
            'blk_68: {
                if ops::i32_eq(l23, 1116728i32) != 0 {
                    'blk_69: {
                        if ops::i32_lt_u(l24, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_70: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 8i32), ops::i32_ne(s_i32_1, 3i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    return Ok(l24);
                }
            }
            return Ok(l24);
        }
    }
    'blk_71: {
        if ops::i32_eq(l2, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_72: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l25 = s_i32_0;
            'blk_73: {
                if ops::i32_and(ops::i32_eq(l25, 1i32), ops::i32_and(ops::i32_ne(l23, 1116645i32), ops::i32_ne(l23, 1116646i32))) != 0 {
                    return Ok(1i32);
                }
            }
            vm.deduct_1(host)?;
            'blk_74: {
                if ops::i32_and(ops::i32_ge_u(l23, 1116645i32), ops::i32_le_u(l23, 1116652i32)) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_75: {
                if ops::i32_eq(l23, 1116656i32) != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_76: {
                if ops::i32_eq(l23, 1116693i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, 9i32, l24, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_77: {
                if ops::i32_or(ops::i32_eq(l23, 1116694i32), ops::i32_eq(l23, 1116695i32)) != 0 {
                    return Ok(0i32);
                }
            }
            return Ok(l24);
        }
    }
    'blk_78: {
        if ops::i32_eq(l2, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l24 = s_i32_0;
            'blk_79: {
                if ops::i32_eq(l24, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_80: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_81: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            vm.deduct_1(host)?;
            'blk_82: {
                if ops::i32_eq(l23, 1116696i32) != 0 {
                    return Ok(0i32);
                }
            }
            return Ok(l24);
        }
    }
    'blk_83: {
        if ops::i32_or(ops::i32_eq(l2, 28i32), ops::i32_eq(l2, 29i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_4a4290f34e37(vm, dispatch, g_map, c_map, l0, s_i32_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_84: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
            return Ok(s_i32_0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_236f829d505c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    l5 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l3, 1i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, s_i32_1, host)?;
            return Ok(2i32);
        }
    }
    'blk_2: {
        if ops::i32_eq(l3, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 2228434i32) != 0 {
                    s_i64_1 = ops::i64_load(vm, 0, l1, 24u32)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l5, s_i64_1, host)?;
                } else {
                    s_i64_1 = ops::i64_load(vm, 0, l1, 24u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_wrap_i64(s_i64_1), host)?;
                }
            }
            return Ok(l14);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 3i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_add(16i32, l8), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 16i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 12i32, host)?;
            l10 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_gt_u(ops::i32_add(l10, 8i32), l8) != 0 {
                        break 'blk_5;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, ops::i32_add(l7, l10), 0u32)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l5, s_i64_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 55i32, 0i32, ops::i32_add(16i32, l10), host)?;
                    l10 = ops::i32_add(l10, 8i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l8) != 0 {
                        break 'blk_7;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l7, l10), 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 58i32, 0i32, ops::i32_add(16i32, l10), host)?;
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, 3i32, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_9: {
        if ops::i32_eq(l3, 4i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_11: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_add(16i32, ops::i32_shl(l12, 2i32)), host)?;
            l17 = s_i32_0;
            l13 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_12;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_14: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_15: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_add(16i32, ops::i32_mul(l12, l20)), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 16i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 8i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 54i32, 2i32, 12i32, host)?;
            l13 = 0i32;
            vm.deduct_1(host)?;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_16;
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l5, l20, l21, ops::i32_add(16i32, ops::i32_mul(l13, l20)), host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l14, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_18: {
        if ops::i32_eq(l3, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            'blk_19: {
                if ops::i32_eqz(l12) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
                    return Ok(8i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_shl(l12, 2i32), host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, ops::i32_shl(l12, 2i32), host)?;
            l18 = s_i32_0;
            l13 = 0i32;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_20;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_22: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    l16 = s_i32_0;
                    'blk_23: {
                        if ops::i32_eqz(l16) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    ops::i32_store(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32, l15)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l12, l18, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l5, l14, l17, host)?;
            return Ok(l14);
        }
    }
    'blk_24: {
        if ops::i32_eq(l3, 6i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 22usize, l4, s_i32_1, s_i32_2, host)?;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 23usize, l4, s_i32_1, s_i32_2, host)?;
                }
            }
            l22 = s_i32_0;
            'blk_26: {
                if ops::i32_lt_s(l22, 0i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l22, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l23, 32u32)?;
            'blk_27: {
                if ops::i32_ne(l12, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l23, 28u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_shl(l12, 2i32), host)?;
            l17 = s_i32_0;
            l13 = 0i32;
            'blk_28: {
                'blk_29: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_28;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_30: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32)?;
                    'blk_31: {
                        if ops::i32_ne(l15, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_29;
                    break 'blk_29;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l22, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l5, l14, l17, host)?;
            return Ok(l14);
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 7i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l14 = s_i32_0;
            'blk_33: {
                if ops::i32_eq(l14, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 25usize, l14, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l14, host)?;
            l24 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            'blk_34: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_35: {
                if ops::i32_ge_u(l13, l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
            l26 = ops::i32_add(s_i32_0, ops::i32_shl(l13, 4i32));
            s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l26, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l26, 0u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 26usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_36: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l14 = s_i32_0;
            'blk_37: {
                if ops::i32_eq(l14, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 25usize, l14, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l14, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
            'blk_38: {
                if ops::i32_eq(s_i32_0, 10i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 32u32)?;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l13 = s_i32_0;
            'blk_39: {
                if ops::i32_ge_u(l13, l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l24, 20u32)?;
            l26 = ops::i32_add(s_i32_0, ops::i32_shl(l13, 4i32));
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l27 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l27, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_40: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
            'blk_41: {
                if ops::i32_ne(l15, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l28 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l28, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l24, 16u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l29 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, l6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l27, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l8, host)?;
            dispatch.call_p_i32_ret_void(vm, c_map, 27usize, l5, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l26, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l26, 0u32)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l5, s_i32_1, s_i32_2, s_i32_3, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l29, host)?;
            return Ok(l14);
        }
    }
    'blk_42: {
        if ops::i32_eq(l3, 9i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            vm.deduct_1(host)?;
            'blk_44: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_45: {
                if ops::i32_ne(l15, 7i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            'blk_46: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116692i32, 1116689i32, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 9i32, l14, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_47: {
        if ops::i32_eq(l3, 10i32) != 0 {
            l53 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_48: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_2, host)?;
                    l53 = ops::i32_add(1i32, s_i32_1);
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            'blk_49: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
                    l30 = s_i32_0;
                    'blk_50: {
                        if l30 != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l30, 16u32)?;
                            'blk_51: {
                                if ops::i32_and(l53, ops::i32_ne(ops::i32_sub(l53, 1i32), s_i32_2)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l0, l30, host)?;
                            return Ok(s_i32_0);
                        }
                    }
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 31usize, l4, l53, s_i32_2, s_i32_3, s_i32_4, host)?;
            l31 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l31, 32u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 35i32, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l31, 28u32)?;
            return Ok(s_i32_0);
        }
    }
    'blk_52: {
        if ops::i32_eq(l3, 11i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            vm.deduct_1(host)?;
            'blk_53: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_54: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l32, host)?;
            l12 = s_i32_0;
            'blk_55: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    l34 = s_i32_0;
                    l13 = 0i32;
                    'blk_56: {
                        'blk_57: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l34, host)?;
                            if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                break 'blk_56;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l34, l13, host)?;
                            l30 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l30, 4u32)?;
                            s_i32_3 = ops::i32_load(vm, 0, l1, 8u32)?;
                            s_i32_4 = ops::i32_load(vm, 0, l1, 12u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 32usize, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host)?;
                            'blk_58: {
                                if ops::i32_and(s_i32_0, s_i32_1) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
                                    'blk_59: {
                                        if s_i32_0 != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l15 = s_i32_0;
                                            'blk_60: {
                                                if ops::i32_eq(l15, 1i32) != 0 {
                                                    return Ok(1i32);
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_ne(l15, l14) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 33usize, l5, s_i32_1, l14, l19, host)?;
                                        }
                                    }
                                    return Ok(0i32);
                                }
                            }
                            l13 = ops::i32_add(l13, 1i32);
                            continue 'blk_57;
                            break 'blk_57;
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            l35 = -1i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            'blk_62: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_63: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_64: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
                    l35 = s_i32_0;
                }
            }
            'blk_65: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, l19)?;
                    ops::i32_store(vm, 0, l30, 16u32, l14)?;
                    ops::i32_store(vm, 0, l30, 20u32, 1i32)?;
                    ops::i32_store(vm, 0, l30, 24u32, l35)?;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, s_i32_0, l30, host)?;
                }
            }
            return Ok(0i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_66: {
        if ops::i32_eq(l3, 12i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            'blk_67: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_68: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_69: {
                if ops::i32_ne(l15, l14) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l32, host)?;
            l12 = s_i32_0;
            'blk_70: {
                if ops::i32_gt_u(l12, 0i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l32, ops::i32_sub(l12, 1i32), host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
                    l30 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                    ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, l19)?;
                    ops::i32_store(vm, 0, l30, 16u32, l14)?;
                    ops::i32_store(vm, 0, l30, 20u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 24u32, -1i32)?;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, s_i32_0, l30, host)?;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_71: {
        if ops::i32_eq(l3, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_72: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
            l30 = s_i32_0;
            'blk_73: {
                if ops::i32_eqz(l30) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 20u32)?;
            'blk_74: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 16u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_75: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
                    'blk_76: {
                        if ops::i32_ne(s_i32_0, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_77: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_78: {
                if ops::i32_ne(l15, l14) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            'blk_79: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 33usize, l5, s_i32_1, l14, l19, host)?;
                } else {
                    s_i32_2 = ops::i32_load(vm, 0, l30, 12u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, s_i32_2, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 24u32)?;
                    l35 = s_i32_0;
                    'blk_80: {
                        if ops::i32_ge_s(l35, 0i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l35, host)?;
                        }
                    }
                }
            }
            return Ok(0i32);
        }
    }
    'blk_81: {
        if ops::i32_or(ops::i32_eq(l3, 14i32), ops::i32_eq(l3, 24i32)) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_82: {
                if ops::i32_and(ops::i32_eq(l3, 14i32), s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Ok(0i32);
        }
    }
    'blk_83: {
        if ops::i32_eq(l3, 16i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 34usize, l0, s_i32_1, l2, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_84: {
        if ops::i32_eq(l3, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_85: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l11, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, ops::i32_add(16i32, ops::i32_shl(l12, 2i32)), host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, ops::i32_add(4i32, ops::i32_shl(l12, 2i32)), host)?;
            l18 = s_i32_0;
            l13 = 0i32;
            'blk_86: {
                'blk_87: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_86;
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_2, host)?;
                    ops::i32_store(vm, 0, ops::i32_add(l18, ops::i32_shl(l13, 2i32)), 0u32, s_i32_1)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_87;
                    break 'blk_87;
                }
            }
            l36 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_88: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 36usize, l0, s_i32_1, s_i32_2, host)?;
                    l36 = s_i32_0;
                }
            }
            'blk_89: {
                if l36 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 16u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l37, l12, l18, host)?;
                    'blk_90: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_3 = ops::i32_load(vm, 0, l1, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 38usize, l4, s_i32_1, s_i32_2, s_i32_3, l12, l18, host)?;
                    l37 = s_i32_0;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l37, 32u32)?;
            l14 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l38 = ops::i32_and(l2, ops::i32_eq(s_i32_1, s_i32_2));
            l13 = 0i32;
            'blk_91: {
                'blk_92: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l13, l12) != 0 {
                        break 'blk_91;
                    }
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l11, l13, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_93: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l17, l19, host)?;
                    l13 = ops::i32_add(l13, 1i32);
                    continue 'blk_92;
                    break 'blk_92;
                }
            }
            'blk_94: {
                if ops::i32_eqz(l36) != 0 {
                    'blk_95: {
                        if l38 != 0 {
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                            l13 = 0i32;
                            'blk_96: {
                                'blk_97: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_96;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_97;
                                    break 'blk_97;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l37, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 18i32, s_i32_2, host)?;
                            return Ok(1i32);
                        } else {
                            l13 = 0i32;
                            'blk_98: {
                                'blk_99: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_98;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_99;
                                    break 'blk_99;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l37, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            'blk_100: {
                                if ops::i32_eq(l14, 1i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                                }
                            }
                            return Ok(l14);
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 20u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
                    l40 = s_i32_0;
                    l13 = 0i32;
                    'blk_101: {
                        'blk_102: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l39, host)?;
                            if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                break 'blk_101;
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l39, l13, host)?;
                            l41 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l41, 0u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l41, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 29usize, l0, s_i32_1, s_i32_2, host)?;
                            l30 = s_i32_0;
                            'blk_103: {
                                if ops::i32_eqz(l30) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                            'blk_104: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                                    'blk_105: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l40, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l0, l30, host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
                                    l19 = s_i32_0;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l40, l19, host)?;
                                }
                            }
                            l13 = ops::i32_add(l13, 1i32);
                            continue 'blk_102;
                            break 'blk_102;
                        }
                    }
                    'blk_106: {
                        if l38 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            'blk_107: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l36, 12u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_108: {
                                        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                                            'blk_109: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                                }
                                            }
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                            l19 = s_i32_0;
                                            'blk_110: {
                                                if ops::i32_ge_s(l19, 0i32) != 0 {
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 36i32, s_i32_2, host)?;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                            'blk_111: {
                                                if ops::i32_ge_s(s_i32_0, 0i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                                                }
                                            }
                                            l19 = s_i32_0;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                                        }
                                    }
                                }
                            }
                            l13 = 0i32;
                            'blk_112: {
                                'blk_113: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_112;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l40, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_113;
                                    break 'blk_113;
                                }
                            }
                            l13 = 0i32;
                            'blk_114: {
                                'blk_115: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_114;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_115;
                                    break 'blk_115;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l36, 8u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 18i32, s_i32_2, host)?;
                            return Ok(1i32);
                        } else {
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            'blk_116: {
                                if s_i32_0 != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 35i32, s_i32_2, host)?;
                                }
                            }
                            l13 = 0i32;
                            'blk_117: {
                                'blk_118: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                    if ops::i32_ge_u(l13, s_i32_1) != 0 {
                                        break 'blk_117;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l40, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_118;
                                    break 'blk_118;
                                }
                            }
                            l13 = 0i32;
                            'blk_119: {
                                'blk_120: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l13, l12) != 0 {
                                        break 'blk_119;
                                    }
                                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l17, l13, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, s_i32_2, host)?;
                                    l13 = ops::i32_add(l13, 1i32);
                                    continue 'blk_120;
                                    break 'blk_120;
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l36, 8u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            'blk_121: {
                                if ops::i32_eq(l14, 1i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                                }
                            }
                            return Ok(l14);
                        }
                    }
                }
            }
        }
    }
    'blk_122: {
        if ops::i32_eq(l3, 17i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_123: {
                if ops::i32_eq(l15, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_124: {
                if ops::i32_ne(l15, 2i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_1, host)?;
            l42 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l0, s_i32_1, host)?;
            l43 = s_i32_0;
            'blk_125: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    s_i32_0 = l43;
                } else {
                    'blk_126: {
                        if ops::i32_eq(l43, 1i32) != 0 {
                            s_i32_0 = l42;
                        } else {
                            'blk_127: {
                                if ops::i32_eq(l42, l43) != 0 {
                                    s_i32_0 = l42;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                }
            }
            l14 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 4i32, s_i32_2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_add(s_i32_1, 1i32))?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            'blk_128: {
                if ops::i32_and(ops::i32_eq(l42, 1i32), ops::i32_eq(l43, 1i32)) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
                    return Ok(1i32);
                }
            }
            return Ok(l14);
        }
    }
    'blk_129: {
        if ops::i32_eq(l3, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l48 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l48)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 3i32, 0i32, host)?;
            l49 = ops::i32_add(l48, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l49)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_131: {
                if ops::i32_ne(l15, 1i32) != 0 {
                    'blk_132: {
                        if ops::i32_ne(l15, 2i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 69i32, host)?;
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 13i32, ops::i32_sub(s_i32_2, l48), host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l48)?;
                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
                    l52 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l52, l51, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l42 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                    ops::i32_store(vm, 0, l52, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
                    'blk_133: {
                        if ops::i32_ne(l42, 1i32) != 0 {
                            'blk_134: {
                                if ops::i32_ne(l42, 0i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, l49), host)?;
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            return Ok(0i32);
        }
    }
    'blk_135: {
        if ops::i32_eq(l3, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_136: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_137: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_ret_void(vm, c_map, 10usize, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l14, host)?;
            'blk_138: {
                if ops::i32_ne(l42, s_i32_1) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l9 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228432i32, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l19 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 40i32, 2i32, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l9, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l5, 40i32, 2i32, 4i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l48 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l48)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 3i32, 0i32, host)?;
            l50 = ops::i32_add(l48, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l50)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 79i32, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 13i32, ops::i32_sub(s_i32_2, l48), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 108i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 26usize, l5, l20, l21, 0i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 2i32, 0i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
            l49 = ops::i32_add(s_i32_0, 1i32);
            ops::i32_store(vm, 0, l0, 36u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 16i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 32i32, host)?;
            l30 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            ops::i32_store(vm, 0, l30, 0u32, s_i32_1)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            ops::i32_store(vm, 0, l30, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l30, 12u32, l19)?;
            ops::i32_store(vm, 0, l30, 16u32, l14)?;
            ops::i32_store(vm, 0, l30, 24u32, -1i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l34, l30, host)?;
            ops::i32_store(vm, 0, l33, 0u32, l34)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
            ops::i32_store(vm, 0, l33, 4u32, s_i32_1)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l32 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l32, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l49)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l52, l51, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l15 = s_i32_0;
            'blk_139: {
                if ops::i32_and(ops::i32_ne(l15, 1i32), ops::i32_ne(l15, 0i32)) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
            ops::i32_store(vm, 0, l52, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            s_i32_1 = ops::i32_load(vm, 0, l32, 4u32)?;
            ops::i32_store(vm, 0, l32, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 106i32, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, l50), host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
            ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
            return Ok(0i32);
        }
    }
    'blk_140: {
        if ops::i32_eq(l3, 20i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l52, host)?;
            l12 = s_i32_0;
            'blk_141: {
                if ops::i32_eqz(l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l52, ops::i32_sub(l12, 1i32), host)?;
            l51 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l51, 0u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, s_i32_3), host)?;
            return Ok(1i32);
        }
    }
    'blk_142: {
        if ops::i32_eq(l3, 21i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l52, host)?;
            l12 = s_i32_0;
            'blk_143: {
                if ops::i32_eqz(l12) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l52, ops::i32_sub(l12, 1i32), host)?;
            l51 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l0, 36u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l51, 4u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 12i32, ops::i32_sub(s_i32_2, s_i32_3), host)?;
            return Ok(1i32);
        }
    }
    'blk_144: {
        if ops::i32_eq(l3, 22i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
            'blk_145: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.deduct_1(host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            'blk_146: {
                if s_i32_0 != 0 {
                    'blk_147: {
                        if ops::i32_eq(l14, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 1i32, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l15 = s_i32_0;
                    'blk_148: {
                        if ops::i32_eq(l15, 1i32) != 0 {
                            return Ok(1i32);
                        }
                    }
                    'blk_149: {
                        if ops::i32_ne(l15, l14) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l14, host)?;
                    l16 = s_i32_0;
                    'blk_150: {
                        if l16 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
                            l19 = s_i32_0;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l19, host)?;
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l19, host)?;
                        } else {
                            dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                        }
                    }
                } else {
                    'blk_151: {
                        if ops::i32_ne(l14, 0i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 39usize, l0, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 15i32, host)?;
            return Ok(1i32);
        }
    }
    'blk_152: {
        if ops::i32_eq(l3, 23i32) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 0i32, host)?;
            return Ok(1i32);
        }
    }
    vm.deduct_1(host)?;
    'blk_153: {
        if ops::i32_eq(l3, 25i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_154: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_155: {
                if ops::i32_eq(l53, 1116655i32) != 0 {
                    'blk_156: {
                        if ops::i32_lt_u(l42, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l12 = s_i32_0;
                    'blk_157: {
                        if ops::i32_eq(l12, 8i32) != 0 {
                            s_i32_0 = 1116688i32;
                        } else {
                            'blk_158: {
                                if ops::i32_eq(l12, 9i32) != 0 {
                                    s_i32_0 = 1116689i32;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    l7 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116655i32, 2i32, l7, 1114387i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(7i32);
                }
            }
            'blk_159: {
                if ops::i32_eq(l53, 1116697i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_160: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    'blk_161: {
                        if ops::i32_lt_u(l42, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_162: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
                    'blk_163: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116697i32, 2i32, 1116689i32, 1114387i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l15, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_164: {
                if ops::i32_eq(l53, 1116728i32) != 0 {
                    'blk_165: {
                        if ops::i32_lt_u(l42, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_166: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 8i32), ops::i32_ne(s_i32_1, 3i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116728i32, 2i32, 1116688i32, 2228427i32, 0i32, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            'blk_167: {
                if ops::i32_eq(l53, 1116644i32) != 0 {
                    return Ok(2i32);
                }
            }
            'blk_168: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116641i32), ops::i32_le_u(l53, 1116643i32)) != 0 {
                    return Ok(5i32);
                }
            }
            return Ok(l42);
        }
    }
    'blk_169: {
        if ops::i32_eq(l3, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_170: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_171: {
                if ops::i32_or(ops::i32_eq(l53, 1116645i32), ops::i32_eq(l53, 1116646i32)) != 0 {
                    'blk_172: {
                        if ops::i32_ne(l42, 2i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 40usize, l5, 4i32, 2228432i32, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
                    ops::i32_store(vm, 0, l0, 36u32, ops::i32_add(s_i32_1, 1i32))?;
                    'blk_173: {
                        if ops::i32_eq(l53, 1116645i32) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l43 = s_i32_0;
                            'blk_174: {
                                if ops::i32_and(ops::i32_ne(l43, 1i32), ops::i32_ne(l43, 2i32)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 0i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 5i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l43 = s_i32_0;
                            'blk_175: {
                                if ops::i32_and(ops::i32_ne(l43, 1i32), ops::i32_ne(l43, 2i32)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
                    ops::i32_store(vm, 0, l0, 36u32, ops::i32_sub(s_i32_1, 1i32))?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 11i32, host)?;
                    return Ok(2i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l42, host)?;
            l16 = s_i32_0;
            'blk_176: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l45 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            vm.deduct_1(host)?;
            'blk_177: {
                if ops::i32_eq(l43, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l43, host)?;
            l16 = s_i32_0;
            'blk_178: {
                if ops::i32_eqz(l16) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l16, host)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            'blk_179: {
                if ops::i32_or(ops::i32_eq(l53, 1116647i32), ops::i32_eq(l53, 1116648i32)) != 0 {
                    'blk_180: {
                        if ops::i32_ne(l42, l43) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l42, host)?;
                    'blk_181: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, l42, host)?;
                    'blk_182: {
                        if s_i32_0 != 0 {
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(2i32);
                        }
                    }
                    'blk_183: {
                        if ops::i32_eq(l42, 8i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 26i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 26i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 0usize, l5, ops::i32_eq(l53, 1116647i32), host)?;
                            return Ok(2i32);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_184: {
                        if ops::i32_eq(s_i32_0, 8i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 43usize, l15, host)?;
                            'blk_185: {
                                if s_i32_0 != 0 {
                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l15, host)?;
                                    s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, l53, 2i32, 1116688i32, s_i32_5, 0i32, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                                    return Ok(2i32);
                                }
                            }
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 45usize, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    'blk_186: {
                        if ops::i32_eq(l53, 1116648i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, 69i32, host)?;
                        }
                    }
                    return Ok(2i32);
                }
            }
            'blk_187: {
                if ops::i32_eq(l53, 1116656i32) != 0 {
                    'blk_188: {
                        if ops::i32_or(ops::i32_lt_u(l42, 8i32), ops::i32_ne(l43, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    'blk_189: {
                        if ops::i32_eq(l12, 8i32) != 0 {
                            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116656i32, 1116688i32, l15, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(l15);
                        } else {
                            'blk_190: {
                                if ops::i32_ne(l12, 9i32) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116656i32, 1116689i32, l15, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                            return Ok(l15);
                        }
                    }
                }
            }
            'blk_191: {
                if ops::i32_eq(l53, 1116658i32) != 0 {
                    'blk_192: {
                        if ops::i32_or(ops::i32_lt_u(l42, 8i32), ops::i32_ne(l42, l43)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_193: {
                        if ops::i32_ne(s_i32_0, 8i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_4 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116658i32, 1116688i32, s_i32_4, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                }
            }
            'blk_194: {
                if ops::i32_eq(l53, 1116693i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_195: {
                        if ops::i32_or(s_i32_0, ops::i32_ne(l43, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116693i32, 1116689i32, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 9i32, l42, host)?;
                    return Ok(s_i32_0);
                }
            }
            'blk_196: {
                if ops::i32_eq(l53, 1116694i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_197: {
                        if ops::i32_or(s_i32_0, ops::i32_lt_u(l42, 8i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_198: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 9i32), ops::i32_ne(s_i32_1, l43)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116694i32, 1116689i32, l43, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
            'blk_199: {
                if ops::i32_eq(l53, 1116695i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    vm.deduct_1(host)?;
                    'blk_200: {
                        if ops::i32_or(s_i32_0, ops::i32_lt_u(l42, 8i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_201: {
                        if ops::i32_ne(s_i32_0, 9i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, 8i32, l15, host)?;
                    'blk_202: {
                        if ops::i32_ne(l43, s_i32_1) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116695i32, 1116689i32, l15, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
            vm.deduct_1(host)?;
            'blk_203: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116637i32), ops::i32_le_u(l53, 1116640i32)) != 0 {
                    'blk_204: {
                        if ops::i32_ne(l43, 5i32) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                }
            }
            'blk_205: {
                if ops::i32_ne(l42, l43) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l53, l42, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            'blk_206: {
                if ops::i32_and(ops::i32_ge_u(l53, 1116649i32), ops::i32_le_u(l53, 1116652i32)) != 0 {
                    return Ok(2i32);
                }
            }
            return Ok(l42);
        }
    }
    'blk_207: {
        if ops::i32_eq(l3, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l53 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_208: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l42, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l45 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l45, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l43 = s_i32_0;
            'blk_209: {
                if ops::i32_eq(l43, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            'blk_210: {
                if ops::i32_ne(l43, 7i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, 2228434i32, host)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l46, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l44 = s_i32_0;
            'blk_211: {
                if ops::i32_eq(l44, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, s_i32_1, host)?;
            l47 = s_i32_0;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 33i32, l47, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l45, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l46, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 32i32, l47, host)?;
            'blk_212: {
                if ops::i32_lt_u(l42, 8i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l42, host)?;
            l24 = s_i32_0;
            vm.deduct_1(host)?;
            'blk_213: {
                if ops::i32_eq(l53, 1116657i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_214: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 8i32), ops::i32_ne(l44, 7i32)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_4 = ops::i32_load(vm, 0, l24, 4u32)?;
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116657i32, 1116688i32, s_i32_4, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(l42);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
                    'blk_215: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_216: {
                        if ops::i32_or(ops::i32_ne(s_i32_0, 9i32), ops::i32_ne(s_i32_1, l44)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    s_i32_2 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 28usize, 1116696i32, 1116689i32, l44, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
                    return Ok(0i32);
                }
            }
        }
    }
    'blk_217: {
        if ops::i32_eq(l3, 28i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_218: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l42, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l14, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116653i32, 3i32, 1114414i32, s_i32_5, s_i32_6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            return Ok(l14);
        }
    }
    'blk_219: {
        if ops::i32_eq(l3, 29i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_236f829d505c(vm, dispatch, g_map, c_map, l0, s_i32_1, 0i32, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l42 = s_i32_0;
            'blk_220: {
                if ops::i32_eq(l42, 1i32) != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, s_i32_1, host)?;
            l14 = s_i32_0;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l42, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 44usize, l14, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 41usize, 1116654i32, 3i32, 1114415i32, s_i32_5, s_i32_6, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 5usize, l5, 16i32, s_i32_2, host)?;
            return Ok(l14);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

}
