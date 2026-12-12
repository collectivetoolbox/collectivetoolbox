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

//! Generated native Rust WebAssembly substitute chunk `85899_88792_3`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_441ac2b13f1f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 21i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l1, ops::i64_extend_i32_u(s_i32_1), host)?;
            l4 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l4, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
            l6 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 4049353342795936883i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
                    l8 = s_i32_1;
                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                    ops::i32_store(vm, 0, l8, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l8, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l8, 16u32, 105i32)?;
                    ops::i32_store8(vm, 0, l8, 17u32, 49i32)?;
                    ops::i32_store8(vm, 0, l8, 18u32, 50i32)?;
                    ops::i32_store8(vm, 0, l8, 19u32, 56i32)?;
                    ops::i32_store8(vm, 0, l8, 20u32, 86i32)?;
                    ops::i32_store8(vm, 0, l8, 21u32, 97i32)?;
                    ops::i32_store8(vm, 0, l8, 22u32, 108i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    let __t0 = 8i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 4049353394335544435i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l9, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 7i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 7i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l10, 16u32, 117i32)?;
                    ops::i32_store8(vm, 0, l10, 17u32, 49i32)?;
                    ops::i32_store8(vm, 0, l10, 18u32, 50i32)?;
                    ops::i32_store8(vm, 0, l10, 19u32, 56i32)?;
                    ops::i32_store8(vm, 0, l10, 20u32, 86i32)?;
                    ops::i32_store8(vm, 0, l10, 21u32, 97i32)?;
                    ops::i32_store8(vm, 0, l10, 22u32, 108i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l10, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    let __t1 = 9i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 26i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7595155167006454899i64)?;
            ops::i32_store8(vm, 0, l11, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l11, 25u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l11, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
                    l12 = s_i32_1;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l12, 16u32, 98i32)?;
                    ops::i32_store8(vm, 0, l12, 17u32, 105i32)?;
                    ops::i32_store8(vm, 0, l12, 18u32, 103i32)?;
                    ops::i32_store8(vm, 0, l12, 19u32, 73i32)?;
                    ops::i32_store8(vm, 0, l12, 20u32, 110i32)?;
                    ops::i32_store8(vm, 0, l12, 21u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l12, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    let __t2 = 10i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t2);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 116i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l13, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 47i32)?;
            ops::i32_store8(vm, 0, l13, 20u32, 114i32)?;
            ops::i32_store8(vm, 0, l13, 21u32, 97i32)?;
            ops::i32_store8(vm, 0, l13, 22u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l13, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
                    l14 = s_i32_1;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l14, 16u32, 114i32)?;
                    ops::i32_store8(vm, 0, l14, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l14, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l14, 19u32, 86i32)?;
                    ops::i32_store8(vm, 0, l14, 20u32, 97i32)?;
                    ops::i32_store8(vm, 0, l14, 21u32, 108i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l14, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    let __t3 = 11i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l15 = s_i32_1;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7382634971110077555i64)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l15, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
                    l16 = s_i32_1;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l16, 16u32, 100i32)?;
                    ops::i32_store8(vm, 0, l16, 17u32, 99i32)?;
                    ops::i32_store8(vm, 0, l16, 18u32, 86i32)?;
                    ops::i32_store8(vm, 0, l16, 19u32, 97i32)?;
                    ops::i32_store8(vm, 0, l16, 20u32, 108i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l16, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    let __t4 = 12i32;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t4);
                } else {
                }
            }
            l17 = l2;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 16i32, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l18 = 16i32;
            l19 = 0i32;
            s_i32_2 = ops::i32_load(vm, 0, l2, 8u32)?;
            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_2, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_441ac2b13f1f(vm, dispatch, g_map, c_map, l0, l1, s_i32_2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l21, 16u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l18)?;
            ops::i32_store(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l24));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 18i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l26 = s_i32_0;
            l27 = l25;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l29 = s_i32_0;
            l30 = 0i32;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l30, l29) != 0 {
                        break 'blk_14;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                    l31 = s_i32_0;
                    'blk_16: {
                        vm.enter_call()?;
                        let __call_res = Self::f_441ac2b13f1f(vm, dispatch, g_map, c_map, l0, l1, l31, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l26, s_i32_1, host)?;
                    }
                    l30 = ops::i32_add(l30, 1i32);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            l32 = 18i32;
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l26, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l32)?;
            ops::i32_store(vm, 0, l35, 4u32, l33)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        } else {
        }
    }
    l37 = l2;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
    }

    #[inline(never)]
    pub fn f_441ac2b13f1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_441ac2b13f1f_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3ca377a075ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l1, 16u32, 7956009399508628595i64)?;
    ops::i32_store8(vm, 0, l1, 24u32, 116i32)?;
    ops::i32_store8(vm, 0, l1, 25u32, 101i32)?;
    ops::i32_store8(vm, 0, l1, 26u32, 114i32)?;
    ops::i32_store8(vm, 0, l1, 27u32, 110i32)?;
    ops::i32_store8(vm, 0, l1, 28u32, 97i32)?;
    ops::i32_store8(vm, 0, l1, 29u32, 108i32)?;
    l2 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l4, l3) != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l3, host)?;
    l6 = s_i64_0;
    l7 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l3)) != 0 {
                break 'blk_2;
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, 65i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, 90i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, 32i32, host)?;
                    l8 = s_i32_0;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l8, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l9 = 0i32;
                    return Ok(l9);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l7, 1i64, host)?;
            l7 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l10 = 1i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_7c45f592b232_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_7c45f592b232(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7c45f592b232_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_773aee108fae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            return Ok(1i32);
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(ops::i64_eq(s_i64_0, s_i64_1)) != 0 {
            return Ok(0i32);
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    'blk_3: {
        if ops::i32_eqz(ops::i64_eq(s_i64_0, s_i64_1)) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_9850ae67f6e4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(ops::i32_eq(s_i32_0, s_i32_1)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_a07e8e24d23d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(ops::i32_eq(s_i32_0, s_i32_1)) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Ok(0i32);
        }
    }
    return Ok(1i32);
    }

    #[inline(never)]
    pub fn f_215a40b5a2d5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_c6c426aca615(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 20i64) != 0 {
            l2 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = ops::i64_sub(l1, 4i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 0i64, 16i64, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 16i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 16i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l8, 16u32, -8753712395831701260i64)?;
    ops::i64_store(vm, 0, l8, 24u32, -8681654801726664460i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l7, l1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l9, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l9, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l9, 18u32, 132i32)?;
            ops::i32_store8(vm, 0, l9, 19u32, 133i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_sub(l7, 16i64), host)?;
    l15 = s_i32_0;
    l16 = 16i64;
    l17 = 0i32;
    l18 = 16i64;
    'blk_4: {
        if ops::i64_ge_u(l7, 5i64) != 0 {
            s_i64_0 = ops::i64_sub(l7, 5i64);
        } else {
            s_i64_0 = 0i64;
        }
    }
    l19 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l18, l19)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l18, host)?;
            l20 = ops::i32_and(s_i32_0, 255i32);
            'blk_7: {
                if ops::i32_eq(l20, 244i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 2i64), host)?;
                    l21 = ops::i32_and(s_i32_0, 255i32);
                    'blk_8: {
                        if ops::i32_le_u(ops::i32_sub(l21, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 1i64), host)?;
                            'blk_9: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 3i64), host)?;
                                    l22 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_10: {
                                        if ops::i32_eq(l21, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l22, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l17 = 1i32;
                                            'blk_12: {
                                                if ops::i64_gt_u(l18, l16) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l16, l18, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l18 = ops::i64_add(l18, 4i64);
                                            l16 = l18;
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 7usize, l0, l18, l7, host)?;
                                            l23 = s_i64_0;
                                            'blk_13: {
                                                if ops::i64_eq(l23, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l18, l23), l7);
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l24 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l25 = s_i32_0;
                                                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                                                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                                                    l26 = l25;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l27 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
                                                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                                                    l28 = l27;
                                                    return Ok(l28);
                                                } else {
                                                }
                                            }
                                            l18 = ops::i64_add(l18, l23);
                                            continue 'blk_6;
                                        } else {
                                        }
                                    }
                                    'blk_15: {
                                        if ops::i32_eq(l21, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l22, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            l29 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l30 = s_i32_0;
                                            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                                            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                                            l31 = l30;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l32 = s_i32_0;
                                            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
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
                    l18 = ops::i64_add(l18, 4i64);
                } else {
                    'blk_17: {
                        if ops::i32_eq(l20, 248i32) != 0 {
                            l18 = ops::i64_add(l18, 5i64);
                        } else {
                            'blk_18: {
                                if ops::i32_lt_u(l20, 128i32) != 0 {
                                    l18 = ops::i64_add(l18, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 7usize, l0, l18, l7, host)?;
                                    l34 = s_i64_0;
                                    'blk_19: {
                                        if ops::i64_eq(l34, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l18, l34), l7);
                                        }
                                    }
                                    'blk_20: {
                                        if s_i32_0 != 0 {
                                            l35 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l36 = s_i32_0;
                                            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                                            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                                            l37 = l36;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l38 = s_i32_0;
                                            ops::i32_store8(vm, 0, l38, 0u32, l35)?;
                                            ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                            l39 = l38;
                                            return Ok(l39);
                                        } else {
                                        }
                                    }
                                    l18 = ops::i64_add(l18, l34);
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
            if ops::i32_eqz(ops::i64_lt_u(l18, l7)) != 0 {
                break 'blk_21;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l18, host)?;
            l40 = ops::i32_and(s_i32_0, 255i32);
            'blk_23: {
                if ops::i32_eq(l40, 244i32) != 0 {
                    l41 = ops::i64_add(l18, 4i64);
                    'blk_24: {
                        if ops::i64_gt_u(l41, l7) != 0 {
                            l42 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store8(vm, 0, l45, 0u32, l42)?;
                            ops::i32_store(vm, 0, l45, 4u32, l44)?;
                            l46 = l45;
                            return Ok(l46);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 2i64), host)?;
                    l47 = ops::i32_and(s_i32_0, 255i32);
                    'blk_25: {
                        if ops::i32_le_u(ops::i32_sub(l47, 131i32), 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 1i64), host)?;
                            'blk_26: {
                                if ops::i32_eq(ops::i32_and(s_i32_0, 255i32), 144i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l18, 3i64), host)?;
                                    l48 = ops::i32_and(s_i32_0, 255i32);
                                    'blk_27: {
                                        if ops::i32_eq(l47, 131i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l48, 191i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            l17 = 1i32;
                                            'blk_29: {
                                                if ops::i64_gt_u(l18, l16) != 0 {
                                                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l16, l18, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            l18 = l41;
                                            l16 = l18;
                                            'blk_30: {
                                                if ops::i64_ge_u(l18, l7) != 0 {
                                                    l49 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                    l51 = l50;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l49)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                                                    l53 = l52;
                                                    return Ok(l53);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 7usize, l0, l18, l7, host)?;
                                            l54 = s_i64_0;
                                            'blk_31: {
                                                if ops::i64_eq(l54, 0i64) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i64_gt_u(ops::i64_add(l18, l54), l7);
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l55 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                                    l57 = l56;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                    l58 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                                                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                                                    l59 = l58;
                                                    return Ok(l59);
                                                } else {
                                                }
                                            }
                                            l18 = ops::i64_add(l18, l54);
                                            continue 'blk_22;
                                        } else {
                                        }
                                    }
                                    'blk_33: {
                                        if ops::i32_eq(l47, 132i32) != 0 {
                                            s_i32_0 = ops::i32_eq(l48, 133i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l60 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l61 = s_i32_0;
                                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                                            l62 = l61;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l63 = s_i32_0;
                                            ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                            l64 = l63;
                                            return Ok(l64);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l18 = l41;
                } else {
                    'blk_35: {
                        if ops::i32_eq(l40, 248i32) != 0 {
                            l65 = ops::i64_add(l18, 5i64);
                            'blk_36: {
                                if ops::i64_gt_u(l65, l7) != 0 {
                                    l66 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                                    l68 = l67;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store8(vm, 0, l69, 0u32, l66)?;
                                    ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                    l70 = l69;
                                    return Ok(l70);
                                } else {
                                }
                            }
                            l18 = l65;
                        } else {
                            'blk_37: {
                                if ops::i32_lt_u(l40, 128i32) != 0 {
                                    l18 = ops::i64_add(l18, 1i64);
                                } else {
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 7usize, l0, l18, l7, host)?;
                                    l71 = s_i64_0;
                                    'blk_38: {
                                        if ops::i64_eq(l71, 0i64) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i64_gt_u(ops::i64_add(l18, l71), l7);
                                        }
                                    }
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            l72 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l73 = s_i32_0;
                                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                            l74 = l73;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                            l75 = s_i32_0;
                                            ops::i32_store8(vm, 0, l75, 0u32, l72)?;
                                            ops::i32_store(vm, 0, l75, 4u32, l74)?;
                                            l76 = l75;
                                            return Ok(l76);
                                        } else {
                                        }
                                    }
                                    l18 = ops::i64_add(l18, l71);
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
        if ops::i32_eqz(l17) != 0 {
            l77 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, 16i64, l7, host)?;
            l78 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l77)?;
            ops::i32_store(vm, 0, l79, 4u32, l78)?;
            l80 = l79;
            return Ok(l80);
        } else {
        }
    }
    'blk_41: {
        if ops::i64_gt_u(l7, l16) != 0 {
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l16, l7, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l15, s_i32_1, host)?;
        } else {
        }
    }
    l81 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l15, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l83 = s_i32_0;
    ops::i32_store8(vm, 0, l83, 0u32, l81)?;
    ops::i32_store(vm, 0, l83, 4u32, l82)?;
    l84 = l83;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_6b0b72a523bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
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
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l4 = s_i32_0;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
    l9 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l9, 2239i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l10 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l12 = s_i32_0;
                    l13 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    return Ok(l15);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    'blk_5: {
                        if ops::i64_ge_u(s_i64_0, l2) != 0 {
                            l17 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                            l18 = s_i32_0;
                            l19 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                            ops::i32_store(vm, 0, l20, 4u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            l21 = l20;
                            return Ok(l21);
                        } else {
                            l22 = 1i32;
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                            l23 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 3i64, host)?;
                            l24 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                            ops::i32_store(vm, 0, l25, 4u32, l23)?;
                            ops::i64_store(vm, 0, l25, 8u32, l24)?;
                            l26 = l25;
                            return Ok(l26);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                    l27 = 1i32;
                    l28 = l16;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l29 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l27)?;
                    ops::i32_store(vm, 0, l30, 4u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    return Ok(l31);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l9, 255i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            'blk_7: {
                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l33 = s_i32_0;
                    l34 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                    ops::i32_store(vm, 0, l35, 4u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    s_i32_0 = l35;
                } else {
                    l36 = 1i32;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l37 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l38 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l36)?;
                    ops::i32_store(vm, 0, l39, 4u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    s_i32_0 = l39;
                }
            }
        } else {
            l40 = 1i32;
            l41 = l8;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l42 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l40)?;
            ops::i32_store(vm, 0, l43, 4u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            s_i32_0 = l43;
        }
    }
    l44 = s_i32_0;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_e9d910f2850b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l9 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
    l10 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
            l12 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l12, 271i32) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
                    l14 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                    l15 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    return Ok(l17);
                } else {
                }
            }
            l18 = l11;
            'blk_6: {
                if ops::i32_eq(l12, 2239i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                    'blk_7: {
                        if ops::i64_ge_u(s_i64_0, l2) != 0 {
                            l19 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                            l21 = l20;
                            l22 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store8(vm, 0, l23, 0u32, l19)?;
                            ops::i32_store(vm, 0, l23, 4u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            return Ok(l24);
                        } else {
                        }
                    }
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l18, host)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 2i64, host)?;
                            'blk_9: {
                                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                                    l25 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                    l27 = l26;
                                    l28 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store8(vm, 0, l29, 0u32, l25)?;
                                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(l30);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 2i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l18 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 3i64, host)?;
                            l10 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 2i64, host)?;
                            l10 = s_i64_0;
                        }
                    }
                } else {
                    'blk_10: {
                        if ops::i32_eq(l12, 255i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                            'blk_11: {
                                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                                    l31 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                    l33 = l32;
                                    l34 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store8(vm, 0, l35, 0u32, l31)?;
                                    ops::i32_store(vm, 0, l35, 4u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    return Ok(l36);
                                } else {
                                }
                            }
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l18 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 2i64, host)?;
                            l10 = s_i64_0;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                            l10 = s_i64_0;
                        }
                    }
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
            'blk_12: {
                if ops::i64_ne(s_i64_0, 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l18, 0u32)?;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, 127i64);
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                    l39 = l38;
                    l40 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l37)?;
                    ops::i32_store(vm, 0, l41, 4u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    return Ok(l42);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l18, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, s_i32_1, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l43 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    l45 = l44;
    l46 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l43)?;
    ops::i32_store(vm, 0, l47, 4u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l48 = l47;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_af70e6f6b98e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 5i64, host)?;
    'blk_1: {
        if ops::i64_gt_u(s_i64_0, l2) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l4)?;
            ops::i32_store(vm, 0, l8, 8u32, l6)?;
            ops::i64_store(vm, 0, l8, 16u32, l7)?;
            l9 = l8;
            return Ok(l9);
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
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l10)?;
            ops::i32_store(vm, 0, l15, 4u32, l11)?;
            ops::i32_store(vm, 0, l15, 8u32, l13)?;
            ops::i64_store(vm, 0, l15, 16u32, l14)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l1, 2i64), host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_sub(l2, l1), host)?;
    l18 = s_i32_0;
    l19 = ops::i64_add(l1, 4i64);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l2)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
            l21 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l21, 261i32) != 0 {
                    l22 = 1i32;
                    l23 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
                    l24 = s_i32_0;
                    l25 = ops::i64_add(l19, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l22)?;
                    ops::i32_store(vm, 0, l26, 4u32, l23)?;
                    ops::i32_store(vm, 0, l26, 8u32, l24)?;
                    ops::i64_store(vm, 0, l26, 16u32, l25)?;
                    l27 = l26;
                    return Ok(l27);
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l21, 2239i32) != 0 {
                    l28 = ops::i64_add(l19, 1i64);
                    'blk_9: {
                        if ops::i64_ge_u(l28, l2) != 0 {
                            l29 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                            l30 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                            l32 = l31;
                            l33 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                            l34 = s_i32_0;
                            ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                            ops::i32_store(vm, 0, l34, 4u32, l30)?;
                            ops::i32_store(vm, 0, l34, 8u32, l32)?;
                            ops::i64_store(vm, 0, l34, 16u32, l33)?;
                            l35 = l34;
                            return Ok(l35);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l28, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l36, host)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l37 = ops::i64_add(l19, 2i64);
                            'blk_11: {
                                if ops::i64_ge_u(l37, l2) != 0 {
                                    l38 = 0i32;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                                    l39 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                    l41 = l40;
                                    l42 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store8(vm, 0, l43, 0u32, l38)?;
                                    ops::i32_store(vm, 0, l43, 4u32, l39)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l41)?;
                                    ops::i64_store(vm, 0, l43, 16u32, l42)?;
                                    l44 = l43;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l37, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, s_i32_1, host)?;
                            l19 = ops::i64_add(l19, 3i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, l36, host)?;
                            l19 = ops::i64_add(l19, 2i64);
                        }
                    }
                } else {
                    'blk_12: {
                        if ops::i32_eq(l21, 255i32) != 0 {
                            l45 = ops::i64_add(l19, 1i64);
                            'blk_13: {
                                if ops::i64_ge_u(l45, l2) != 0 {
                                    l46 = 0i32;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
                                    l47 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l48 = s_i32_0;
                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                    l49 = l48;
                                    l50 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                    l51 = s_i32_0;
                                    ops::i32_store8(vm, 0, l51, 0u32, l46)?;
                                    ops::i32_store(vm, 0, l51, 4u32, l47)?;
                                    ops::i32_store(vm, 0, l51, 8u32, l49)?;
                                    ops::i64_store(vm, 0, l51, 16u32, l50)?;
                                    l52 = l51;
                                    return Ok(l52);
                                } else {
                                }
                            }
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l45, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, s_i32_1, host)?;
                            l19 = ops::i64_add(l19, 2i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, l20, host)?;
                            l19 = ops::i64_add(l19, 1i64);
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l53 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
    l56 = l55;
    l57 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l58 = s_i32_0;
    ops::i32_store8(vm, 0, l58, 0u32, l53)?;
    ops::i32_store(vm, 0, l58, 4u32, l54)?;
    ops::i32_store(vm, 0, l58, 8u32, l56)?;
    ops::i64_store(vm, 0, l58, 16u32, l57)?;
    l59 = l58;
    return Ok(l59);
    }

}
