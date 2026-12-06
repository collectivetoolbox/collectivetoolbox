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
    SubstituteModuleMeta, SubstituteVm, WasmLinearMemory,
    WasmSubstituteDescriptor, WasmSubstituteHost, WasmSubstituteInstance,
    WasmTable, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_14a85231e8f4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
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
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = l3;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i64_0 = 0i64;
            l5 = s_i64_0;
            s_i64_0 = 0i64;
            l6 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t0 = __call_res?;
            s_i32_0 = __t0;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i64_1 = l5;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l7;
            s_i64_1 = l6;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i64_0 = 0i64;
            l9 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i64_1 = l9;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    s_i64_1 = l1;
    s_i64_2 = 1114112i64;
    l16 = s_i64_2;
    s_i64_2 = 0i64;
    l17 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_2 = __t4;
    l18 = s_i32_2;
    s_i32_2 = l18;
    s_i64_3 = l16;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l18;
    s_i64_3 = l17;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l18;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l19 = s_i32_0;
    s_i32_0 = l19;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l20 = s_i32_0;
    s_i32_0 = l20;
    s_i32_1 = 517i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l20;
            s_i32_1 = 518i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l21 = s_i32_0;
            s_i64_0 = 0i64;
            l22 = s_i64_0;
            s_i64_0 = 0i64;
            l23 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            l24 = s_i32_0;
            s_i32_0 = l24;
            s_i64_1 = l22;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l24;
            s_i64_1 = l23;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l24;
            l25 = s_i32_0;
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l26 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l27 = s_i32_0;
            s_i32_0 = l27;
            s_i32_1 = l25;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l27;
            s_i64_1 = l26;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l27;
            l28 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l29 = s_i32_0;
            s_i32_0 = l29;
            s_i32_1 = l29;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l29;
            l30 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l31 = s_i32_0;
            s_i32_0 = l31;
            s_i32_1 = l21;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l31;
            s_i32_1 = l28;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l31;
            s_i32_1 = l30;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l31;
            l32 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l32;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l20;
    s_i32_1 = 203i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = l1;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l33 = s_i64_0;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l33;
                    s_i64_1 = l3;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = l0;
                    s_i64_1 = l33;
                    s_i64_2 = 1114112i64;
                    l34 = s_i64_2;
                    s_i64_2 = 0i64;
                    l35 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_2 = __t11;
                    l36 = s_i32_2;
                    s_i32_2 = l36;
                    s_i64_3 = l34;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l36;
                    s_i64_3 = l35;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l36;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    s_i32_1 = 204i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l37 = s_i32_0;
                            s_i64_0 = 0i64;
                            l38 = s_i64_0;
                            s_i64_0 = 0i64;
                            l39 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t14 = __call_res?;
                            s_i32_0 = __t14;
                            l40 = s_i32_0;
                            s_i32_0 = l40;
                            s_i64_1 = l38;
                            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                            s_i32_0 = l40;
                            s_i64_1 = l39;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l40;
                            l41 = s_i32_0;
                            s_i64_0 = l33;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l42 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_0 = __t15;
                            l43 = s_i32_0;
                            s_i32_0 = l43;
                            s_i32_1 = l41;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l43;
                            s_i64_1 = l42;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l43;
                            l44 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t16 = __call_res?;
                            s_i32_0 = __t16;
                            l45 = s_i32_0;
                            s_i32_0 = l45;
                            s_i32_1 = l45;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l45;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l45;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l45;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l45;
                            l46 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i32_0 = __t17;
                            l47 = s_i32_0;
                            s_i32_0 = l47;
                            s_i32_1 = l37;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = l44;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = l46;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l47;
                            l48 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l48;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i64_0 = l33;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l33 = s_i64_0;
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            s_i32_0 = 2i32;
            l49 = s_i32_0;
            s_i64_0 = 0i64;
            l50 = s_i64_0;
            s_i64_0 = 0i64;
            l51 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l52 = s_i32_0;
            s_i32_0 = l52;
            s_i64_1 = l50;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l52;
            s_i64_1 = l51;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l52;
            l53 = s_i32_0;
            s_i64_0 = 0i64;
            l54 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            l55 = s_i32_0;
            s_i32_0 = l55;
            s_i32_1 = l53;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l55;
            s_i64_1 = l54;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l55;
            l56 = s_i32_0;
            s_i32_0 = 57i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            l57 = s_i32_0;
            s_i32_0 = l57;
            s_i32_1 = l57;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l57;
            s_i32_1 = 41i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l57;
            s_i32_1 = 41i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l57;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l57;
            s_i64_1 = 7234315298837589589i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l57;
            s_i64_1 = 3329057541406802976i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l57;
            s_i64_1 = 2320532699852522542i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l57;
            s_i64_1 = 7214900135215393122i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l57;
            s_i64_1 = 7881706605830567009i64;
            ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
            s_i32_0 = l57;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 56u32, s_i32_1)?;
            s_i32_0 = l57;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t21 = __call_res?;
            s_i32_0 = __t21;
            l58 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            l59 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = l59;
            s_i32_1 = l49;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l59;
            s_i32_1 = l56;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l59;
            s_i32_1 = l58;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l59;
            l60 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l60;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    l61 = s_i32_0;
    s_i32_0 = 0i32;
    l62 = s_i32_0;
    s_i32_0 = l20;
    s_i32_1 = 260i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = 260i32;
            l61 = s_i32_0;
            s_i32_0 = 261i32;
            l62 = s_i32_0;
        } else {
            s_i32_0 = l20;
            s_i32_1 = 6i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 6i32;
                    l61 = s_i32_0;
                    s_i32_0 = 7i32;
                    l62 = s_i32_0;
                } else {
                    s_i32_0 = l20;
                    s_i32_1 = 310i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 310i32;
                            l61 = s_i32_0;
                            s_i32_0 = 311i32;
                            l62 = s_i32_0;
                        } else {
                            s_i32_0 = l20;
                            s_i32_1 = 559i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 559i32;
                                    l61 = s_i32_0;
                                    s_i32_0 = 560i32;
                                    l62 = s_i32_0;
                                } else {
                                    s_i32_0 = l20;
                                    s_i32_1 = 2215i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 2215i32;
                                            l61 = s_i32_0;
                                            s_i32_0 = 2216i32;
                                            l62 = s_i32_0;
                                        } else {
                                            s_i32_0 = l20;
                                            s_i32_1 = 511i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 511i32;
                                                    l61 = s_i32_0;
                                                    s_i32_0 = 512i32;
                                                    l62 = s_i32_0;
                                                } else {
                                                    s_i32_0 = l20;
                                                    s_i32_1 = 390i32;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 390i32;
                                                            l61 = s_i32_0;
                                                            s_i32_0 = 391i32;
                                                            l62 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = l20;
                                                            s_i32_1 = 393i32;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                            'blk_15: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 393i32;
                                                                    l61 = s_i32_0;
                                                                    s_i32_0 = 394i32;
                                                                    l62 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = l20;
                                                                    s_i32_1 = 395i32;
                                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                                    'blk_16: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 395i32;
                                                                            l61 = s_i32_0;
                                                                            s_i32_0 = 396i32;
                                                                            l62 = s_i32_0;
                                                                        } else {
                                                                            s_i32_0 = 1i32;
                                                                            l63 = s_i32_0;
                                                                            s_i64_0 = 0i64;
                                                                            l64 = s_i64_0;
                                                                            s_i64_0 = 0i64;
                                                                            l65 = s_i64_0;
                                                                            s_i32_0 = 16i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                                            vm.exit_call();
                                                                            let __t23 = __call_res?;
                                                                            s_i32_0 = __t23;
                                                                            l66 = s_i32_0;
                                                                            s_i32_0 = l66;
                                                                            s_i64_1 = l64;
                                                                            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                                                                            s_i32_0 = l66;
                                                                            s_i64_1 = l65;
                                                                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                                                            s_i32_0 = l66;
                                                                            l67 = s_i32_0;
                                                                            s_i64_0 = 0i64;
                                                                            l68 = s_i64_0;
                                                                            s_i32_0 = 16i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                                            vm.exit_call();
                                                                            let __t24 = __call_res?;
                                                                            s_i32_0 = __t24;
                                                                            l69 = s_i32_0;
                                                                            s_i32_0 = l69;
                                                                            s_i32_1 = l67;
                                                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                                            s_i32_0 = l69;
                                                                            s_i64_1 = l68;
                                                                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                                                            s_i32_0 = l69;
                                                                            l70 = s_i32_0;
                                                                            s_i32_0 = 16i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                                            vm.exit_call();
                                                                            let __t25 = __call_res?;
                                                                            s_i32_0 = __t25;
                                                                            l71 = s_i32_0;
                                                                            s_i32_0 = l71;
                                                                            s_i32_1 = l71;
                                                                            s_i32_2 = 16i32;
                                                                            vm.deduct_1(host)?;
                                                                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                                            s_i32_0 = l71;
                                                                            s_i32_1 = 0i32;
                                                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                                            s_i32_0 = l71;
                                                                            s_i32_1 = 0i32;
                                                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                                            s_i32_0 = l71;
                                                                            s_i32_1 = 1i32;
                                                                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                                                            s_i32_0 = l71;
                                                                            l72 = s_i32_0;
                                                                            s_i32_0 = 12i32;
                                                                            vm.enter_call()?;
                                                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                                                            vm.exit_call();
                                                                            let __t26 = __call_res?;
                                                                            s_i32_0 = __t26;
                                                                            l73 = s_i32_0;
                                                                            s_i32_0 = l73;
                                                                            s_i32_1 = l63;
                                                                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                                            s_i32_0 = l73;
                                                                            s_i32_1 = l70;
                                                                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                                            s_i32_0 = l73;
                                                                            s_i32_1 = l72;
                                                                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                                            s_i32_0 = l73;
                                                                            l74 = s_i32_0;
                                                                            s_i32_0 = l2;
                                                                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                                                            s_i32_0 = l74;
                                                                            return Ok(s_i32_0);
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
    s_i64_0 = 1i64;
    l75 = s_i64_0;
    s_i64_0 = l1;
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    l76 = s_i64_0;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l76;
            s_i64_1 = l3;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i64_0 = l75;
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_17;
            }
            s_i32_0 = l0;
            s_i64_1 = l76;
            s_i64_2 = 1114112i64;
            l77 = s_i64_2;
            s_i64_2 = 0i64;
            l78 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_2 = __t27;
            l79 = s_i32_2;
            s_i32_2 = l79;
            s_i64_3 = l77;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l79;
            s_i64_3 = l78;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l79;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l80 = s_i32_0;
            s_i32_0 = l80;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l80;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i64_0 = l76;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l81 = s_i64_0;
                    s_i32_0 = l80;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l81;
                            s_i64_1 = l3;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l0;
                                    s_i64_1 = l81;
                                    s_i64_2 = 1114112i64;
                                    l82 = s_i64_2;
                                    s_i64_2 = 0i64;
                                    l83 = s_i64_2;
                                    s_i32_2 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
                                    vm.exit_call();
                                    let __t30 = __call_res?;
                                    s_i32_2 = __t30;
                                    l84 = s_i32_2;
                                    s_i32_2 = l84;
                                    s_i64_3 = l82;
                                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                    s_i32_2 = l84;
                                    s_i64_3 = l83;
                                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                    s_i32_2 = l84;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i32_2, host);
                                    vm.exit_call();
                                    let __t31 = __call_res?;
                                    s_i32_0 = __t31;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t32 = __call_res?;
                                    s_i32_0 = __t32;
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
                            s_i64_0 = l76;
                            s_i64_1 = 3i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l76 = s_i64_0;
                        } else {
                            s_i64_0 = l76;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l76 = s_i64_0;
                        }
                    }
                    s_i64_0 = l76;
                    s_i64_1 = l3;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 2i32;
                            l85 = s_i32_0;
                            s_i64_0 = 0i64;
                            l86 = s_i64_0;
                            s_i64_0 = 0i64;
                            l87 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t33 = __call_res?;
                            s_i32_0 = __t33;
                            l88 = s_i32_0;
                            s_i32_0 = l88;
                            s_i64_1 = l86;
                            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                            s_i32_0 = l88;
                            s_i64_1 = l87;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l88;
                            l89 = s_i32_0;
                            s_i64_0 = 0i64;
                            l90 = s_i64_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            l91 = s_i32_0;
                            s_i32_0 = l91;
                            s_i32_1 = l89;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l91;
                            s_i64_1 = l90;
                            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                            s_i32_0 = l91;
                            l92 = s_i32_0;
                            s_i32_0 = 51i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t35 = __call_res?;
                            s_i32_0 = __t35;
                            l93 = s_i32_0;
                            s_i32_0 = l93;
                            s_i32_1 = l93;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 35i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 35i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i64_1 = 7453010347657421124i64;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l93;
                            s_i64_1 = 2334395545444115744i64;
                            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                            s_i32_0 = l93;
                            s_i64_1 = 7358993273063698025i64;
                            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                            s_i32_0 = l93;
                            s_i64_1 = 7022836284501352818i64;
                            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 108i32;
                            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 117i32;
                            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
                            s_i32_0 = l93;
                            s_i32_1 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
                            s_i32_0 = l93;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                            vm.exit_call();
                            let __t36 = __call_res?;
                            s_i32_0 = __t36;
                            l94 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                            vm.exit_call();
                            let __t37 = __call_res?;
                            s_i32_0 = __t37;
                            l95 = s_i32_0;
                            s_i32_0 = l95;
                            s_i32_1 = l85;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l95;
                            s_i32_1 = l92;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l95;
                            s_i32_1 = l94;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l95;
                            l96 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l96;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = l80;
                    s_i32_1 = 260i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l61;
                            s_i32_1 = 260i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 2i32;
                                    l97 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    l98 = s_i64_0;
                                    s_i64_0 = 0i64;
                                    l99 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t38 = __call_res?;
                                    s_i32_0 = __t38;
                                    l100 = s_i32_0;
                                    s_i32_0 = l100;
                                    s_i64_1 = l98;
                                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                                    s_i32_0 = l100;
                                    s_i64_1 = l99;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l100;
                                    l101 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    l102 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t39 = __call_res?;
                                    s_i32_0 = __t39;
                                    l103 = s_i32_0;
                                    s_i32_0 = l103;
                                    s_i32_1 = l101;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l103;
                                    s_i64_1 = l102;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l103;
                                    l104 = s_i32_0;
                                    s_i32_0 = 44i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t40 = __call_res?;
                                    s_i32_0 = __t40;
                                    l105 = s_i32_0;
                                    s_i32_0 = l105;
                                    s_i32_1 = l105;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 28i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 28i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i64_1 = 7309449274987998805i64;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l105;
                                    s_i64_1 = 3474019277248667748i64;
                                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                                    s_i32_0 = l105;
                                    s_i64_1 = 2334382385932429600i64;
                                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 108i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 105i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 116i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 101i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = 25i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t41 = __call_res?;
                                    s_i32_1 = __t41;
                                    l106 = s_i32_1;
                                    s_i32_1 = l106;
                                    s_i32_2 = l106;
                                    s_i32_3 = 16i32;
                                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                                    s_i32_1 = l106;
                                    s_i32_2 = 9i32;
                                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                                    s_i32_1 = l106;
                                    s_i32_2 = 9i32;
                                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                                    s_i32_1 = l106;
                                    s_i32_2 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                                    s_i32_1 = l106;
                                    s_i64_2 = 8461244959900328306i64;
                                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                                    s_i32_1 = l106;
                                    s_i32_2 = 101i32;
                                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                                    s_i32_1 = l106;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t42 = __call_res?;
                                    s_i32_0 = __t42;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t43 = __call_res?;
                                    s_i32_0 = __t43;
                                    l107 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t44 = __call_res?;
                                    s_i32_0 = __t44;
                                    l108 = s_i32_0;
                                    s_i32_0 = l108;
                                    s_i32_1 = l97;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l108;
                                    s_i32_1 = l104;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l108;
                                    s_i32_1 = l107;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l108;
                                    l109 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l109;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i64_0 = l76;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l110 = s_i64_0;
                            s_i32_0 = 0i32;
                            l111 = s_i32_0;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    s_i64_0 = l110;
                                    s_i64_1 = l3;
                                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                    if s_i32_0 != 0 {
                                        break 'blk_28;
                                    }
                                    s_i32_0 = l0;
                                    s_i64_1 = l110;
                                    s_i64_2 = 1114112i64;
                                    l112 = s_i64_2;
                                    s_i64_2 = 0i64;
                                    l113 = s_i64_2;
                                    s_i32_2 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host);
                                    vm.exit_call();
                                    let __t45 = __call_res?;
                                    s_i32_2 = __t45;
                                    l114 = s_i32_2;
                                    s_i32_2 = l114;
                                    s_i64_3 = l112;
                                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                    s_i32_2 = l114;
                                    s_i64_3 = l113;
                                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                    s_i32_2 = l114;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i64_1, s_i32_2, host);
                                    vm.exit_call();
                                    let __t46 = __call_res?;
                                    s_i32_0 = __t46;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t47 = __call_res?;
                                    s_i32_0 = __t47;
                                    l115 = s_i32_0;
                                    s_i32_0 = l115;
                                    s_i32_1 = 255i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = l110;
                                            s_i64_1 = 2i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l110 = s_i64_0;
                                        } else {
                                            s_i32_0 = l115;
                                            s_i32_1 = 261i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l110;
                                                    s_i64_1 = 1i64;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    l110 = s_i64_0;
                                                    s_i32_0 = 1i32;
                                                    l111 = s_i32_0;
                                                    break 'blk_28;
                                                } else {
                                                    s_i64_0 = l110;
                                                    s_i64_1 = 1i64;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    l110 = s_i64_0;
                                                }
                                            }
                                        }
                                    }
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            s_i32_0 = l111;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 2i32;
                                    l116 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    l117 = s_i64_0;
                                    s_i64_0 = 0i64;
                                    l118 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t48 = __call_res?;
                                    s_i32_0 = __t48;
                                    l119 = s_i32_0;
                                    s_i32_0 = l119;
                                    s_i64_1 = l117;
                                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                                    s_i32_0 = l119;
                                    s_i64_1 = l118;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l119;
                                    l120 = s_i32_0;
                                    s_i64_0 = 0i64;
                                    l121 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t49 = __call_res?;
                                    s_i32_0 = __t49;
                                    l122 = s_i32_0;
                                    s_i32_0 = l122;
                                    s_i32_1 = l120;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l122;
                                    s_i64_1 = l121;
                                    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
                                    s_i32_0 = l122;
                                    l123 = s_i32_0;
                                    s_i32_0 = 44i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t50 = __call_res?;
                                    s_i32_0 = __t50;
                                    l124 = s_i32_0;
                                    s_i32_0 = l124;
                                    s_i32_1 = l124;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 28i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 28i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i64_1 = 7234315298837589589i64;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l124;
                                    s_i64_1 = 2334102057711398432i64;
                                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                                    s_i32_0 = l124;
                                    s_i64_1 = 3327650184000725828i64;
                                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 68i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 99i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 32i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 50i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                                    s_i32_0 = l124;
                                    s_i32_1 = 26i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t51 = __call_res?;
                                    s_i32_1 = __t51;
                                    l125 = s_i32_1;
                                    s_i32_1 = l125;
                                    s_i32_2 = l125;
                                    s_i32_3 = 16i32;
                                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    s_i32_2 = 10i32;
                                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    s_i32_2 = 10i32;
                                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    s_i32_2 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    s_i64_2 = 8243122689105998134i64;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                                    s_i32_1 = l125;
                                    s_i32_2 = 97i32;
                                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    s_i32_2 = 108i32;
                                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                                    s_i32_1 = l125;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t52 = __call_res?;
                                    s_i32_0 = __t52;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t53 = __call_res?;
                                    s_i32_0 = __t53;
                                    l126 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t54 = __call_res?;
                                    s_i32_0 = __t54;
                                    l127 = s_i32_0;
                                    s_i32_0 = l127;
                                    s_i32_1 = l116;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l127;
                                    s_i32_1 = l123;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l127;
                                    s_i32_1 = l126;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l127;
                                    l128 = s_i32_0;
                                    s_i32_0 = l2;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l128;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i64_0 = l110;
                            l76 = s_i64_0;
                        } else {
                            s_i32_0 = l80;
                            s_i32_1 = l61;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l75;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l75 = s_i64_0;
                                } else {
                                    s_i32_0 = l80;
                                    s_i32_1 = l62;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = l75;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                            l75 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                            s_i64_0 = l76;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l76 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i64_0 = l75;
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_35: {
        if s_i32_0 != 0 {
            s_i32_0 = 2i32;
            l129 = s_i32_0;
            s_i64_0 = 0i64;
            l130 = s_i64_0;
            s_i64_0 = 0i64;
            l131 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t55 = __call_res?;
            s_i32_0 = __t55;
            l132 = s_i32_0;
            s_i32_0 = l132;
            s_i64_1 = l130;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l132;
            s_i64_1 = l131;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l132;
            l133 = s_i32_0;
            s_i64_0 = 0i64;
            l134 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t56 = __call_res?;
            s_i32_0 = __t56;
            vm.deduct_1(host)?;
            l135 = s_i32_0;
            s_i32_0 = l135;
            s_i32_1 = l133;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l135;
            s_i64_1 = l134;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l135;
            l136 = s_i32_0;
            s_i32_0 = 47i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t57 = __call_res?;
            s_i32_0 = __t57;
            l137 = s_i32_0;
            s_i32_0 = l137;
            s_i32_1 = l137;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i64_1 = 7234315298837589589i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l137;
            s_i64_1 = 2334102027345487392i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l137;
            s_i64_1 = 8026294581038178678i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l137;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 116i32;
            ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 97i32;
            ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 105i32;
            ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 44u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 45u32, s_i32_1)?;
            s_i32_0 = l137;
            s_i32_1 = 114i32;
            ops::i32_store8(vm, 0, s_i32_0, 46u32, s_i32_1)?;
            s_i32_0 = l137;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t58 = __call_res?;
            s_i32_0 = __t58;
            l138 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
            vm.exit_call();
            let __t59 = __call_res?;
            s_i32_0 = __t59;
            l139 = s_i32_0;
            s_i32_0 = l139;
            s_i32_1 = l129;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l139;
            s_i32_1 = l136;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l139;
            s_i32_1 = l138;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l139;
            l140 = s_i32_0;
            s_i32_0 = l2;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l140;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    l141 = s_i32_0;
    s_i64_0 = 0i64;
    l142 = s_i64_0;
    s_i64_0 = 0i64;
    l143 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t60 = __call_res?;
    s_i32_0 = __t60;
    l144 = s_i32_0;
    s_i32_0 = l144;
    s_i64_1 = l142;
    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
    s_i32_0 = l144;
    s_i64_1 = l143;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l144;
    l145 = s_i32_0;
    s_i64_0 = l76;
    l146 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t61 = __call_res?;
    s_i32_0 = __t61;
    vm.deduct_1(host)?;
    l147 = s_i32_0;
    s_i32_0 = l147;
    s_i32_1 = l145;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l147;
    s_i64_1 = l146;
    ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
    s_i32_0 = l147;
    l148 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t62 = __call_res?;
    s_i32_0 = __t62;
    l149 = s_i32_0;
    s_i32_0 = l149;
    s_i32_1 = l149;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l149;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l149;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l149;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l149;
    l150 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t63 = __call_res?;
    s_i32_0 = __t63;
    l151 = s_i32_0;
    s_i32_0 = l151;
    s_i32_1 = l141;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l151;
    s_i32_1 = l148;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l151;
    s_i32_1 = l150;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l151;
    l152 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l152;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_63237f5c5e01(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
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
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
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
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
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
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l4 = s_i32_0;
    s_i32_0 = l0;
    l5 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l2;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l6 = s_i64_0;
    s_i64_0 = l6;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l9;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l9;
            l10 = s_i32_0;
            s_i64_0 = l2;
            l11 = s_i64_0;
            s_i32_0 = 49i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 33i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 33i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i64_1 = 8746398594471190892i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i64_1 = 8319108854100224288i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i64_1 = 2338340626399456873i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i64_1 = 7310579615589884272i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l12;
            s_i32_1 = 114i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l12;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l13 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i64_1 = l11;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l14;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l15;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l5;
    s_i32_1 = l1;
    s_i64_2 = l6;
    s_i64_3 = 1114112i64;
    l16 = s_i64_3;
    s_i64_3 = 0i64;
    l17 = s_i64_3;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_3 = __t5;
    l18 = s_i32_3;
    s_i32_3 = l18;
    s_i64_4 = l16;
    ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
    s_i32_3 = l18;
    s_i64_4 = l17;
    ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
    s_i32_3 = l18;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, s_i32_3, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_1 = __t6;
    s_i64_2 = 1114370i64;
    l19 = s_i64_2;
    s_i64_2 = 0i64;
    l20 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_2 = __t7;
    l21 = s_i32_2;
    s_i32_2 = l21;
    s_i64_3 = l19;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l21;
    s_i64_3 = l20;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l21;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l22 = s_i32_0;
    s_i32_0 = l22;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l22;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l23 = s_i32_0;
            s_i32_0 = 0i32;
            l24 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l25 = s_i32_0;
            s_i32_0 = l25;
            s_i32_1 = l25;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l25;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l25;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l25;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l25;
            l26 = s_i32_0;
            s_i64_0 = l2;
            l27 = s_i64_0;
            s_i32_0 = l22;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l28 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l29 = s_i32_0;
            s_i32_0 = l29;
            s_i32_1 = l23;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = l24;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i32_1 = l26;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l29;
            s_i64_1 = l27;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l29;
            s_i32_1 = l28;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l29;
            l30 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l30;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l22;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l31 = s_i32_0;
            s_i32_0 = 0i32;
            l32 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l33 = s_i32_0;
            s_i32_0 = l33;
            s_i32_1 = l33;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l33;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l33;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l33;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l33;
            l34 = s_i32_0;
            s_i64_0 = l2;
            l35 = s_i64_0;
            s_i32_0 = 48i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l36 = s_i32_0;
            s_i32_0 = l36;
            s_i32_1 = l36;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i64_1 = 8746398594471190892i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l36;
            s_i64_1 = 7310021098310300192i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l36;
            s_i64_1 = 3611996045403299955i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l36;
            s_i64_1 = 3611996045634844725i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l36;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_1 = __t13;
            l37 = s_i32_1;
            vm.deduct_1(host)?;
            s_i32_1 = l37;
            s_i32_2 = l37;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i64_2 = 7881706585693632821i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l37;
            s_i32_2 = 101i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 116i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 101i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l37;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l37;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t14 = __call_res?;
            s_i32_0 = __t14;
            s_i32_1 = 25i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_1 = __t15;
            l38 = s_i32_1;
            s_i32_1 = l38;
            s_i32_2 = l38;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l38;
            s_i32_2 = 9i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l38;
            s_i32_2 = 9i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l38;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l38;
            s_i64_2 = 7308895112555032419i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l38;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l38;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            l39 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l40 = s_i32_0;
            s_i32_0 = l40;
            s_i32_1 = l31;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l40;
            s_i32_1 = l32;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l40;
            s_i32_1 = l34;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l40;
            s_i64_1 = l35;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l40;
            s_i32_1 = l39;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l40;
            l41 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l41;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l6;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t19 = __call_res?;
    s_i64_0 = __t19;
    l6 = s_i64_0;
    s_i32_0 = l5;
    s_i32_1 = l1;
    s_i64_2 = l6;
    s_i32_3 = l3;
    s_i32_4 = 1i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, s_i32_4, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_0 = __t20;
    l42 = s_i32_0;
    s_i32_0 = l42;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l42;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l42;
            l43 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l43;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l42;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    s_i64_1 = 0i64;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i32_0 = __t21;
    l44 = s_i32_0;
    s_i32_0 = l44;
    l45 = s_i32_0;
    s_i32_0 = l45;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l46 = s_i32_0;
            s_i32_0 = l46;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i32_1 = l42;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_ne(s_i64_0, s_i64_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    l47 = s_i32_0;
                    s_i32_0 = 0i32;
                    l48 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                    s_i32_1 = l49;
                    vm.deduct_1(host)?;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l49;
                    l50 = s_i32_0;
                    s_i64_0 = l2;
                    l51 = s_i64_0;
                    s_i32_0 = 36i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l52 = s_i32_0;
                    s_i32_0 = l52;
                    s_i32_1 = l52;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 20i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 20i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = 8746398594471190892i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l52;
                    s_i64_1 = 7310021098310300192i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 115i32;
                    ops::i32_store8(vm, 0, s_i32_0, 32u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 32i32;
                    ops::i32_store8(vm, 0, s_i32_0, 33u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 97i32;
                    ops::i32_store8(vm, 0, s_i32_0, 34u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 32i32;
                    ops::i32_store8(vm, 0, s_i32_0, 35u32, s_i32_1)?;
                    s_i32_0 = l52;
                    s_i32_1 = 29i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_1 = __t24;
                    l53 = s_i32_1;
                    s_i32_1 = l53;
                    s_i32_2 = l53;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i64_2 = 6566359772972345715i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 115i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 114i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 105i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l53;
                    s_i32_2 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l53;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i32_0 = __t25;
                    s_i32_1 = 27i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_1 = __t26;
                    l54 = s_i32_1;
                    s_i32_1 = l54;
                    s_i32_2 = l54;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 11i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 11i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i64_2 = 7887324063362735463i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l54;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t28 = __call_res?;
                    s_i32_0 = __t28;
                    l55 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l56 = s_i32_0;
                    s_i32_0 = l56;
                    s_i32_1 = l47;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l48;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l50;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i64_1 = l51;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l55;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l56;
                    l57 = s_i32_0;
                    s_i32_0 = l4;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l57;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l46;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
        } else {
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l58 = s_i32_0;
            s_i32_0 = l5;
            l59 = s_i32_0;
            s_i32_0 = 0i32;
            l60 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            l61 = s_i32_0;
            s_i32_0 = l61;
            s_i32_1 = l61;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l61;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l61;
            s_i32_1 = 0i32;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l61;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l61;
            l62 = s_i32_0;
            s_i64_0 = l2;
            l63 = s_i64_0;
            s_i32_0 = l58;
            l64 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t31 = __call_res?;
            s_i32_0 = __t31;
            l65 = s_i32_0;
            s_i32_0 = l65;
            s_i32_1 = l59;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l65;
            s_i32_1 = l60;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l65;
            s_i32_1 = l62;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l65;
            s_i64_1 = l63;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l65;
            s_i32_1 = l64;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l65;
            l66 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l66;
            return Ok(s_i32_0);
        }
    }
    l67 = s_i32_0;
    s_i32_0 = l1;
    s_i32_1 = l42;
    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 16u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t32 = __call_res?;
    s_i64_0 = __t32;
    l6 = s_i64_0;
    s_i64_0 = l6;
    vm.deduct_1(host)?;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l68 = s_i32_0;
            s_i32_0 = 0i32;
            l69 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t33 = __call_res?;
            s_i32_0 = __t33;
            l70 = s_i32_0;
            s_i32_0 = l70;
            s_i32_1 = l70;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l70;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l70;
            l71 = s_i32_0;
            s_i64_0 = l2;
            l72 = s_i64_0;
            s_i32_0 = 52i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t34 = __call_res?;
            s_i32_0 = __t34;
            l73 = s_i32_0;
            s_i32_0 = l73;
            s_i32_1 = l73;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i64_1 = 7234315298837589589i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l73;
            s_i64_1 = 3330470413848495136i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l73;
            s_i64_1 = 2321945572294214702i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l73;
            s_i64_1 = 7310579615589884272i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l73;
            s_i32_1 = 114i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 32i32;
            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 105i32;
            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 51u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 25i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_1 = __t35;
            l74 = s_i32_1;
            s_i32_1 = l74;
            s_i32_2 = l74;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l74;
            s_i32_2 = 9i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l74;
            s_i32_2 = 9i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l74;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l74;
            s_i64_2 = 7022007265769122848i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l74;
            s_i32_2 = 121i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l74;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_0 = __t37;
            l75 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            l76 = s_i32_0;
            s_i32_0 = l76;
            s_i32_1 = l68;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = l69;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = l71;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i64_1 = l72;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l76;
            s_i32_1 = l75;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l76;
            l77 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l77;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l5;
    s_i32_1 = l1;
    s_i64_2 = l6;
    s_i64_3 = 1114112i64;
    l78 = s_i64_3;
    s_i64_3 = 0i64;
    l79 = s_i64_3;
    s_i32_3 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_3, host);
    vm.exit_call();
    let __t39 = __call_res?;
    s_i32_3 = __t39;
    l80 = s_i32_3;
    s_i32_3 = l80;
    s_i64_4 = l78;
    ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
    s_i32_3 = l80;
    s_i64_4 = l79;
    ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
    s_i32_3 = l80;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, s_i32_1, s_i64_2, s_i32_3, host);
    vm.exit_call();
    let __t40 = __call_res?;
    s_i32_1 = __t40;
    s_i64_2 = 1114371i64;
    l81 = s_i64_2;
    s_i64_2 = 0i64;
    l82 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
    vm.exit_call();
    let __t41 = __call_res?;
    s_i32_2 = __t41;
    l83 = s_i32_2;
    s_i32_2 = l83;
    s_i64_3 = l81;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l83;
    s_i64_3 = l82;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l83;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_0 = __t42;
    l84 = s_i32_0;
    s_i32_0 = l84;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = l84;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l85 = s_i32_0;
            s_i32_0 = 0i32;
            l86 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t43 = __call_res?;
            s_i32_0 = __t43;
            l87 = s_i32_0;
            s_i32_0 = l87;
            s_i32_1 = l87;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l87;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l87;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l87;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l87;
            l88 = s_i32_0;
            s_i64_0 = l2;
            l89 = s_i64_0;
            s_i32_0 = l84;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l90 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t44 = __call_res?;
            s_i32_0 = __t44;
            l91 = s_i32_0;
            s_i32_0 = l91;
            s_i32_1 = l85;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l91;
            s_i32_1 = l86;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l91;
            s_i32_1 = l88;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l91;
            s_i64_1 = l89;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l91;
            s_i32_1 = l90;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l91;
            l92 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l92;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l84;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            l93 = s_i32_0;
            s_i32_0 = 0i32;
            l94 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t45 = __call_res?;
            s_i32_0 = __t45;
            l95 = s_i32_0;
            s_i32_0 = l95;
            s_i32_1 = l95;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l95;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l95;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l95;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l95;
            l96 = s_i32_0;
            s_i64_0 = l2;
            l97 = s_i64_0;
            s_i32_0 = 48i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t46 = __call_res?;
            s_i32_0 = __t46;
            l98 = s_i32_0;
            s_i32_0 = l98;
            s_i32_1 = l98;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l98;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            vm.deduct_1(host)?;
            s_i32_0 = l98;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l98;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l98;
            s_i64_1 = 8746398594471190892i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l98;
            s_i64_1 = 7310021098310300192i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l98;
            s_i64_1 = 7814980523677524083i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l98;
            s_i64_1 = 8312273157258944633i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l98;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t47 = __call_res?;
            s_i32_1 = __t47;
            l99 = s_i32_1;
            s_i32_1 = l99;
            s_i32_2 = l99;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i64_2 = 6998696519749169780i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l99;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 103i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 117i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 109i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l99;
            s_i32_2 = 101i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l99;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t48 = __call_res?;
            s_i32_0 = __t48;
            s_i32_1 = 32i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_1 = __t49;
            l100 = s_i32_1;
            s_i32_1 = l100;
            s_i32_2 = l100;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l100;
            s_i32_2 = 16i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l100;
            s_i32_2 = 16i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l100;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l100;
            s_i64_2 = 8245922028362691694i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l100;
            s_i64_2 = 4122256148613308517i64;
            ops::i64_store(vm, 0, s_i32_1, 24u32, s_i64_2)?;
            s_i32_1 = l100;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            l101 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l102 = s_i32_0;
            s_i32_0 = l102;
            s_i32_1 = l93;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l102;
            s_i32_1 = l94;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l102;
            s_i32_1 = l96;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l102;
            s_i64_1 = l97;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l102;
            s_i32_1 = l101;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l102;
            l103 = s_i32_0;
            s_i32_0 = l4;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l103;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i64_0 = l6;
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    l104 = s_i64_0;
    s_i32_0 = 0i32;
    l105 = s_i32_0;
    s_i32_0 = l67;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l67;
            s_i32_1 = l67;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i64_2 = 1i64;
            s_i64_1 = ops::i64_sub(s_i64_1, s_i64_2);
            s_i64_2 = 1114112i64;
            l106 = s_i64_2;
            s_i64_2 = 0i64;
            l107 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
            vm.exit_call();
            let __t53 = __call_res?;
            s_i32_2 = __t53;
            l108 = s_i32_2;
            s_i32_2 = l108;
            s_i64_3 = l106;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l108;
            s_i64_3 = l107;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l108;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i32_0 = __t54;
            l109 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l109;
            vm.deduct_1(host)?;
            s_i64_2 = 10i64;
            l110 = s_i64_2;
            s_i64_2 = 0i64;
            l111 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
            vm.exit_call();
            let __t55 = __call_res?;
            s_i32_2 = __t55;
            l112 = s_i32_2;
            s_i32_2 = l112;
            s_i64_3 = l110;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l112;
            s_i64_3 = l111;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l112;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t56 = __call_res?;
            s_i32_0 = __t56;
            l113 = s_i32_0;
            s_i32_0 = l113;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = l113;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = l5;
                    l114 = s_i32_0;
                    s_i32_0 = 0i32;
                    l115 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t57 = __call_res?;
                    s_i32_0 = __t57;
                    l116 = s_i32_0;
                    s_i32_0 = l116;
                    s_i32_1 = l116;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l116;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l116;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l116;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l116;
                    l117 = s_i32_0;
                    s_i64_0 = l2;
                    l118 = s_i64_0;
                    s_i32_0 = l113;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l119 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t58 = __call_res?;
                    s_i32_0 = __t58;
                    l120 = s_i32_0;
                    s_i32_0 = l120;
                    s_i32_1 = l114;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l120;
                    s_i32_1 = l115;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l120;
                    s_i32_1 = l117;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l120;
                    s_i64_1 = l118;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l120;
                    s_i32_1 = l119;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l120;
                    l121 = s_i32_0;
                    s_i32_0 = l4;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l121;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l113;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            l105 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l67;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_0, host);
    vm.exit_call();
    let __t59 = __call_res?;
    s_i32_0 = __t59;
    l122 = s_i32_0;
    s_i32_0 = l122;
    s_i32_1 = l67;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = l105;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = l122;
            s_i64_1 = 10i64;
            l123 = s_i64_1;
            s_i64_1 = 0i64;
            l124 = s_i64_1;
            s_i32_1 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
            vm.exit_call();
            let __t60 = __call_res?;
            s_i32_1 = __t60;
            l125 = s_i32_1;
            s_i32_1 = l125;
            s_i64_2 = l123;
            ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
            vm.deduct_1(host)?;
            s_i32_1 = l125;
            s_i64_2 = l124;
            ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
            s_i32_1 = l125;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
        } else {
        }
    }
    s_i32_0 = l5;
    l126 = s_i32_0;
    s_i32_0 = 1i32;
    l127 = s_i32_0;
    s_i32_0 = l122;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host);
    vm.exit_call();
    let __t61 = __call_res?;
    s_i32_0 = __t61;
    l128 = s_i32_0;
    s_i64_0 = l104;
    l129 = s_i64_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t62 = __call_res?;
    s_i32_0 = __t62;
    vm.deduct_1(host)?;
    l130 = s_i32_0;
    s_i32_0 = l130;
    s_i32_1 = l130;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l130;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l130;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l130;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l130;
    l131 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t63 = __call_res?;
    s_i32_0 = __t63;
    l132 = s_i32_0;
    s_i32_0 = l132;
    s_i32_1 = l126;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i32_1 = l127;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i32_1 = l128;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i64_1 = l129;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l132;
    s_i32_1 = l131;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l132;
    l133 = s_i32_0;
    s_i32_0 = l4;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l133;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_a49cf0686297(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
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
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l6 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l3;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l7 = s_i64_0;
    s_i32_0 = l4;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = l7;
            s_i32_1 = l1;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = l7;
            s_i64_2 = 1114112i64;
            l8 = s_i64_2;
            s_i64_2 = 0i64;
            l9 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_2 = __t1;
            l10 = s_i32_2;
            s_i32_2 = l10;
            s_i64_3 = l8;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l10;
            s_i64_3 = l9;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l10;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l11 = s_i32_0;
            s_i32_0 = l11;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i32_1 = 262i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    s_i64_1 = l7;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    l12 = s_i32_0;
                    s_i32_0 = l12;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 0i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l12;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l13 = s_i32_0;
                            s_i32_0 = l1;
                            s_i32_1 = l13;
                            s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i64_0 = __t5;
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = l12;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = 1i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 1i64;
                                    l14 = s_i64_0;
                                    s_i64_0 = l7;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l7 = s_i64_0;
                                    'blk_6: {
                                        'blk_7: loop {
                                            vm.deduct_1(host)?;
                                            s_i64_0 = l7;
                                            s_i32_1 = l1;
                                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l14;
                                                    s_i64_1 = 0i64;
                                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                            if s_i32_0 != 0 {
                                                break 'blk_6;
                                            }
                                            s_i32_0 = l1;
                                            s_i64_1 = l7;
                                            s_i64_2 = 1114112i64;
                                            l15 = s_i64_2;
                                            s_i64_2 = 0i64;
                                            l16 = s_i64_2;
                                            s_i32_2 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_2, host);
                                            vm.exit_call();
                                            let __t6 = __call_res?;
                                            s_i32_2 = __t6;
                                            l17 = s_i32_2;
                                            s_i32_2 = l17;
                                            s_i64_3 = l15;
                                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                            s_i32_2 = l17;
                                            s_i64_3 = l16;
                                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                            s_i32_2 = l17;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i64_1, s_i32_2, host);
                                            vm.exit_call();
                                            let __t7 = __call_res?;
                                            s_i32_0 = __t7;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                                            vm.exit_call();
                                            let __t8 = __call_res?;
                                            s_i32_0 = __t8;
                                            l18 = s_i32_0;
                                            s_i32_0 = l18;
                                            s_i32_1 = 255i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l7;
                                                    s_i64_1 = 2i64;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    l7 = s_i64_0;
                                                } else {
                                                    s_i32_0 = l18;
                                                    s_i32_1 = 262i32;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                    'blk_10: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = l14;
                                                            s_i64_1 = 1i64;
                                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                            l14 = s_i64_0;
                                                        } else {
                                                            s_i32_0 = l18;
                                                            s_i32_1 = 263i32;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                            'blk_11: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = l14;
                                                                    s_i64_1 = 1i64;
                                                                    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                                                    l14 = s_i64_0;
                                                                } else {
                                                                }
                                                            }
                                                        }
                                                    }
                                                    s_i64_0 = l7;
                                                    s_i64_1 = 1i64;
                                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                                    l7 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_7;
                                            break 'blk_7;
                                        }
                                    }
                                    s_i32_0 = l1;
                                    s_i64_1 = l7;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                                    vm.exit_call();
                                    let __t9 = __call_res?;
                                    s_i64_0 = __t9;
                                    l7 = s_i64_0;
                                } else {
                                    s_i32_0 = l12;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l19 = s_i32_0;
                                    s_i32_0 = l0;
                                    l20 = s_i32_0;
                                    s_i32_0 = 0i32;
                                    l21 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t10 = __call_res?;
                                    s_i32_0 = __t10;
                                    l22 = s_i32_0;
                                    s_i32_0 = l22;
                                    s_i32_1 = l22;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l22;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l22;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l22;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l22;
                                    l23 = s_i32_0;
                                    s_i64_0 = l2;
                                    l24 = s_i64_0;
                                    s_i32_0 = l19;
                                    l25 = s_i32_0;
                                    s_i32_0 = 28i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t11 = __call_res?;
                                    s_i32_0 = __t11;
                                    l26 = s_i32_0;
                                    s_i32_0 = l26;
                                    s_i32_1 = l20;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    s_i32_1 = l21;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    s_i32_1 = l23;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    s_i64_1 = l24;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l26;
                                    s_i32_1 = l25;
                                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                                    s_i32_0 = l26;
                                    l27 = s_i32_0;
                                    s_i32_0 = l6;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l27;
                                    return Ok(s_i32_0);
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = l11;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l1;
                            s_i64_1 = l7;
                            s_i64_2 = 1i64;
                            s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                            vm.exit_call();
                            let __t13 = __call_res?;
                            s_i64_0 = __t13;
                            l7 = s_i64_0;
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l7;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t14 = __call_res?;
    s_i32_0 = __t14;
    l28 = s_i32_0;
    s_i32_0 = l28;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = l28;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l29 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l29;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            l30 = s_i32_0;
            s_i32_0 = l30;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = l30;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = l0;
                    l32 = s_i32_0;
                    s_i32_0 = 1i32;
                    l33 = s_i32_0;
                    s_i32_0 = l31;
                    l34 = s_i32_0;
                    s_i32_0 = l29;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l35 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    l36 = s_i32_0;
                    s_i32_0 = l36;
                    s_i32_1 = l36;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l36;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l36;
                    l37 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_1 = l32;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l33;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l34;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i64_1 = l35;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = l37;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l38;
                } else {
                    s_i32_0 = l0;
                    l39 = s_i32_0;
                    s_i32_0 = 0i32;
                    l40 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                    s_i32_1 = l41;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l41;
                    l42 = s_i32_0;
                    s_i64_0 = l2;
                    l43 = s_i64_0;
                    s_i32_0 = 44i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l44 = s_i32_0;
                    s_i32_0 = l44;
                    s_i32_1 = l44;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i64_1 = 2334111957543710293i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l44;
                    s_i64_1 = 7594873770396181609i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l44;
                    s_i64_1 = 8243107278864020069i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                    s_i32_0 = l44;
                    s_i32_1 = 31i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_1 = __t20;
                    l45 = s_i32_1;
                    s_i32_1 = l45;
                    s_i32_2 = l45;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i64_2 = 7214875747300567328i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 111i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 117i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 109i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
                    s_i32_1 = l45;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 30u32, s_i32_2)?;
                    s_i32_1 = l45;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    l46 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l47 = s_i32_0;
                    s_i32_0 = l47;
                    s_i32_1 = l39;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = l40;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = l42;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l47;
                    s_i64_1 = l43;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l47;
                    s_i32_1 = l46;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l47;
                }
            }
        } else {
            s_i32_0 = l28;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l48 = s_i32_0;
            s_i32_0 = l0;
            l49 = s_i32_0;
            s_i32_0 = 0i32;
            l50 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            l51 = s_i32_0;
            s_i32_0 = l51;
            s_i32_1 = l51;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l51;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l51;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l51;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l51;
            l52 = s_i32_0;
            s_i64_0 = l2;
            l53 = s_i64_0;
            s_i32_0 = l48;
            l54 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l55 = s_i32_0;
            s_i32_0 = l55;
            s_i32_1 = l49;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l55;
            s_i32_1 = l50;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l55;
            s_i32_1 = l52;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l55;
            s_i64_1 = l53;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l55;
            s_i32_1 = l54;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l55;
        }
    }
    vm.deduct_1(host)?;
    l56 = s_i32_0;
    s_i32_0 = l6;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l56;
    return Ok(s_i32_0);
    }

    pub fn f_c59b3a721df2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = l0;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l3 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l3;
            s_i64_1 = 0i64;
            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i64_0 = l3;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
            l3 = s_i64_0;
            s_i32_0 = l0;
            l4 = s_i32_0;
            s_i64_0 = l3;
            l5 = s_i64_0;
            s_i64_0 = l5;
            s_i32_1 = l4;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l6 = s_i32_0;
                    s_i32_0 = l4;
                    s_i64_1 = l5;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t0 = __call_res?;
                    s_i32_0 = __t0;
                    l7 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t1 = __call_res?;
                    s_i32_0 = __t1;
                    l8 = s_i32_0;
                    s_i32_0 = l8;
                    s_i32_1 = l6;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l8;
                    s_i32_1 = l7;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l8;
                } else {
                    s_i32_0 = 0i32;
                    l9 = s_i32_0;
                    s_i64_0 = 0i64;
                    l10 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t2 = __call_res?;
                    s_i32_0 = __t2;
                    l11 = s_i32_0;
                    s_i32_0 = l11;
                    s_i32_1 = l11;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l11;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l11;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l11;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l11;
                    l12 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t3 = __call_res?;
                    s_i32_0 = __t3;
                    l13 = s_i32_0;
                    s_i32_0 = l13;
                    s_i32_1 = l13;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l13;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l13;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l13;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l13;
                    l14 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t4 = __call_res?;
                    s_i32_0 = __t4;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                    s_i64_1 = l10;
                    ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
                    s_i32_0 = l15;
                    s_i32_1 = l12;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l15;
                    s_i32_1 = l14;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l15;
                    l16 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                    vm.exit_call();
                    let __t5 = __call_res?;
                    s_i32_0 = __t5;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                    s_i32_1 = l9;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l17;
                    s_i32_1 = l16;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l17;
                }
            }
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l18;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = l19;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    s_i32_1 = l1;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t6 = __call_res?;
                    s_i32_0 = __t6;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l20 = s_i32_0;
                            s_i32_0 = l19;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = 8i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l22 = s_i32_0;
                            s_i32_0 = l22;
                            s_i32_1 = l20;
                            ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l22;
                            s_i32_1 = l21;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l22;
                            l23 = s_i32_0;
                            s_i32_0 = l2;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l23;
                            return Ok(s_i32_0);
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
    s_i32_0 = 0i32;
    l24 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l25 = s_i32_0;
    s_i32_0 = l25;
    s_i32_1 = l25;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l25;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l25;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l25;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l25;
    l26 = s_i32_0;
    s_i32_0 = 8i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_0 = __t9;
    l27 = s_i32_0;
    s_i32_0 = l27;
    s_i32_1 = l24;
    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l27;
    s_i32_1 = l26;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l27;
    l28 = s_i32_0;
    s_i32_0 = l2;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l28;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    pub fn f_74541fd36256(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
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
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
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
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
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
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l3 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l3;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l4 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l5 = s_i32_0;
            s_i32_0 = l5;
            s_i32_1 = l5;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l5;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l3;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l7 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l8 = s_i32_0;
            s_i32_0 = l8;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l8;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l8;
            l9 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l9;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_1 = l3;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l10 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l11 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l12;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i32_0 = l10;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l13;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l16;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l10;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = l17;
    s_i64_1 = 0i64;
    s_i64_2 = 1114112i64;
    l18 = s_i64_2;
    s_i64_2 = 0i64;
    l19 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_2 = __t7;
    l20 = s_i32_2;
    s_i32_2 = l20;
    s_i64_3 = l18;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l20;
    s_i64_3 = l19;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l20;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t8 = __call_res?;
    s_i32_0 = __t8;
    l21 = s_i32_0;
    s_i32_0 = l21;
    s_i64_1 = 1116039i64;
    l22 = s_i64_1;
    s_i64_1 = 0i64;
    l23 = s_i64_1;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t9 = __call_res?;
    s_i32_1 = __t9;
    l24 = s_i32_1;
    s_i32_1 = l24;
    s_i64_2 = l22;
    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
    s_i32_1 = l24;
    s_i64_2 = l23;
    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
    s_i32_1 = l24;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t10 = __call_res?;
    s_i32_0 = __t10;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_1 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l25 = s_i32_0;
            s_i32_0 = l25;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l26 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                    s_i32_1 = l27;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l27;
                    l28 = s_i32_0;
                    s_i32_0 = l25;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                    s_i32_1 = l26;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = l28;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = l29;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l30;
                    l31 = s_i32_0;
                    s_i32_0 = l1;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l31;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = 0i32;
            l32 = s_i32_0;
            s_i32_0 = l25;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t15 = __call_res?;
            s_i32_0 = __t15;
            l34 = s_i32_0;
            s_i32_0 = l34;
            s_i32_1 = l34;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l34;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l34;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l34;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l34;
            l35 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t16 = __call_res?;
            s_i32_0 = __t16;
            l36 = s_i32_0;
            s_i32_0 = l36;
            s_i32_1 = l32;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i32_1 = l33;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l36;
            s_i32_1 = l35;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l36;
            l37 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l37;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l17;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 1i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_1 = l21;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t17 = __call_res?;
            s_i32_0 = __t17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host);
            vm.exit_call();
            let __t18 = __call_res?;
            s_i32_0 = __t18;
            l38 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = l38;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = l38;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l39 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l40 = s_i32_0;
                    s_i32_0 = l40;
                    s_i32_1 = l40;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l40;
                    l41 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                    s_i32_1 = l39;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l43;
                    s_i32_1 = l41;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l43;
                    s_i32_1 = l42;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l43;
                    l44 = s_i32_0;
                    s_i32_0 = l1;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l44;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l38;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                    s_i32_1 = l38;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l45 = s_i32_0;
                    s_i32_0 = l45;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l46 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i32_0 = __t24;
                            l47 = s_i32_0;
                            s_i32_0 = l47;
                            s_i32_1 = l47;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l47;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l47;
                            l48 = s_i32_0;
                            s_i32_0 = l45;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t25 = __call_res?;
                            s_i32_0 = __t25;
                            l50 = s_i32_0;
                            s_i32_0 = l50;
                            s_i32_1 = l46;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l50;
                            s_i32_1 = l48;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l50;
                            s_i32_1 = l49;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l50;
                            l51 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l51;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = 0i32;
                    l52 = s_i32_0;
                    s_i32_0 = l45;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l54 = s_i32_0;
                    s_i32_0 = l54;
                    s_i32_1 = l54;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l54;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l54;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l54;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l54;
                    l55 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    l56 = s_i32_0;
                    s_i32_0 = l56;
                    s_i32_1 = l52;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l53;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l56;
                    s_i32_1 = l55;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l56;
                    l57 = s_i32_0;
                    s_i32_0 = l1;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l57;
                    return Ok(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_1 = l21;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t28 = __call_res?;
    s_i32_0 = __t28;
    l58 = s_i32_0;
    s_i32_0 = l58;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l58;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l59 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t29 = __call_res?;
            s_i32_0 = __t29;
            l60 = s_i32_0;
            s_i32_0 = l60;
            s_i32_1 = l60;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l60;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l60;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l60;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l60;
            l61 = s_i32_0;
            s_i32_0 = l58;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
            l62 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            l63 = s_i32_0;
            s_i32_0 = l63;
            s_i32_1 = l59;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l63;
            s_i32_1 = l61;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l63;
            s_i32_1 = l62;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l63;
            l64 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l64;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l58;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l65 = s_i32_0;
    s_i32_0 = l65;
    s_i32_1 = vm.get_i32(*g_map.get(1usize).ok_or(WasmTrap::Unreachable)?)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t31 = __call_res?;
    s_i32_0 = __t31;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_1 = l17;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t32 = __call_res?;
            s_i32_0 = __t32;
            l66 = s_i32_0;
            s_i32_0 = l66;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l67 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    l68 = s_i32_0;
                    s_i32_0 = l68;
                    s_i32_1 = l68;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l68;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l68;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l68;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l68;
                    l69 = s_i32_0;
                    s_i32_0 = l66;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_0 = __t34;
                    l71 = s_i32_0;
                    s_i32_0 = l71;
                    s_i32_1 = l67;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l71;
                    s_i32_1 = l69;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l71;
                    s_i32_1 = l70;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l71;
                    l72 = s_i32_0;
                    s_i32_0 = l1;
                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                    s_i32_0 = l72;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = 0i32;
            l73 = s_i32_0;
            s_i32_0 = l66;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l74 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_0 = __t35;
            l75 = s_i32_0;
            s_i32_0 = l75;
            s_i32_1 = l75;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l75;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l75;
            l76 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l77 = s_i32_0;
            s_i32_0 = l77;
            s_i32_1 = l73;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l77;
            s_i32_1 = l74;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l77;
            s_i32_1 = l76;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l77;
            l78 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l78;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_0 = __t37;
    l79 = s_i32_0;
    s_i32_0 = l79;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l79;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l80 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            l81 = s_i32_0;
            s_i32_0 = l81;
            s_i32_1 = l81;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l81;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l81;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l81;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l81;
            l82 = s_i32_0;
            s_i32_0 = l79;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
            l83 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l84 = s_i32_0;
            s_i32_0 = l84;
            s_i32_1 = l80;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l84;
            s_i32_1 = l82;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l84;
            s_i32_1 = l83;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l84;
            l85 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l85;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l79;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 0i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 56i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_0 = __t40;
            l86 = s_i32_0;
            s_i32_0 = l86;
            s_i32_1 = l86;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l86;
            s_i32_1 = 40i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l86;
            s_i32_1 = 40i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l86;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l86;
            s_i64_1 = 4932693271981748035i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l86;
            s_i64_1 = 6081951220957991779i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l86;
            s_i64_1 = 7309940799635019631i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l86;
            s_i64_1 = 6998720700482155889i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l86;
            s_i64_1 = 8101242550510120480i64;
            ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
            s_i32_0 = l86;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
            vm.exit_call();
            let __t41 = __call_res?;
            s_i32_1 = __t41;
            l87 = s_i32_1;
            s_i32_1 = l87;
            s_i32_2 = l87;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            vm.deduct_1(host)?;
            s_i32_1 = l87;
            s_i64_2 = 7310595060052031860i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l87;
            s_i32_2 = 109i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 103i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l87;
            s_i32_2 = 97i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l87;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t42 = __call_res?;
            s_i32_0 = __t42;
            s_i32_1 = 27i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
            vm.exit_call();
            let __t43 = __call_res?;
            s_i32_1 = __t43;
            l88 = s_i32_1;
            s_i32_1 = l88;
            s_i32_2 = l88;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i32_2 = 11i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i32_2 = 11i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i64_2 = 8318255638759106672i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l88;
            s_i32_2 = 104i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i32_2 = 111i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l88;
            s_i32_2 = 116i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l88;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t44 = __call_res?;
            s_i32_0 = __t44;
            l89 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l89;
            let __t45 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, __t45, host);
        } else {
        }
    }
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t46 = __call_res?;
    s_i32_0 = __t46;
    l91 = s_i32_0;
    s_i32_0 = l91;
    s_i32_1 = l91;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l91;
    l90 = s_i32_0;
    s_i32_0 = l65;
    s_i64_1 = 1116304i64;
    l92 = s_i64_1;
    s_i64_1 = 0i64;
    l93 = s_i64_1;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t47 = __call_res?;
    s_i32_1 = __t47;
    l94 = s_i32_1;
    s_i32_1 = l94;
    s_i64_2 = l92;
    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
    s_i32_1 = l94;
    s_i64_2 = l93;
    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
    s_i32_1 = l94;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t48 = __call_res?;
    s_i32_0 = __t48;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_1 = l17;
            s_i32_2 = l90;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_0 = __t49;
            l95 = s_i32_0;
            s_i32_0 = l95;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l96 = s_i32_0;
            s_i32_0 = l96;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = 0i32;
                    l97 = s_i32_0;
                    s_i32_0 = l96;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t50 = __call_res?;
                    s_i32_0 = __t50;
                    l99 = s_i32_0;
                    s_i32_0 = l99;
                    s_i32_1 = l99;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l99;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l99;
                    l100 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t51 = __call_res?;
                    s_i32_0 = __t51;
                    l101 = s_i32_0;
                    s_i32_0 = l101;
                    s_i32_1 = l97;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l101;
                    s_i32_1 = l98;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l101;
                    s_i32_1 = l100;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l101;
                } else {
                    s_i32_0 = 1i32;
                    l102 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.deduct_1(host)?;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t52 = __call_res?;
                    s_i32_0 = __t52;
                    l103 = s_i32_0;
                    s_i32_0 = l103;
                    s_i32_1 = l103;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l103;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l103;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l103;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l103;
                    l104 = s_i32_0;
                    s_i32_0 = l96;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                    vm.exit_call();
                    let __t53 = __call_res?;
                    s_i32_0 = __t53;
                    l106 = s_i32_0;
                    s_i32_0 = l106;
                    s_i32_1 = l102;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l106;
                    s_i32_1 = l104;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l106;
                    s_i32_1 = l105;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l106;
                }
            }
            l107 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l107;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l65;
    s_i64_1 = 1116333i64;
    l108 = s_i64_1;
    s_i64_1 = 0i64;
    l109 = s_i64_1;
    s_i32_1 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
    vm.exit_call();
    let __t54 = __call_res?;
    s_i32_1 = __t54;
    l110 = s_i32_1;
    s_i32_1 = l110;
    s_i64_2 = l108;
    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
    s_i32_1 = l110;
    s_i64_2 = l109;
    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
    vm.deduct_1(host)?;
    s_i32_1 = l110;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t55 = __call_res?;
    s_i32_0 = __t55;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 0i32;
            l111 = s_i32_0;
            s_i32_0 = l65;
            l112 = s_i32_0;
            s_i32_0 = l112;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l113 = s_i32_0;
            s_i32_0 = l112;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l114 = s_i32_0;
            s_i32_0 = 0i32;
            l115 = s_i32_0;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = l115;
                    s_i32_1 = l114;
                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                    if s_i32_0 != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = l113;
                    s_i32_1 = l115;
                    s_i32_2 = 4i32;
                    s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l116 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = l116;
                        s_i32_1 = vm.get_i32(*g_map.get(2usize).ok_or(WasmTrap::Unreachable)?)?;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, s_i32_1, host);
                        vm.exit_call();
                        let __t56 = __call_res?;
                        s_i32_0 = __t56;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                                l111 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    s_i32_0 = l115;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                    l115 = s_i32_0;
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_0 = l111;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l2;
                    s_i32_1 = l65;
                    s_i64_2 = 1116039i64;
                    l117 = s_i64_2;
                    s_i64_2 = 0i64;
                    l118 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                    vm.exit_call();
                    let __t57 = __call_res?;
                    s_i32_2 = __t57;
                    l119 = s_i32_2;
                    s_i32_2 = l119;
                    s_i64_3 = l117;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l119;
                    s_i64_3 = l118;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l119;
                    vm.enter_call()?;
                    let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, s_i32_1, s_i32_2, host);
                    vm.exit_call();
                    let __t58 = __call_res?;
                    s_i32_0 = __t58;
                    l120 = s_i32_0;
                    s_i32_0 = l120;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l2 = s_i32_0;
                    s_i32_0 = l120;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l121 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t59 = __call_res?;
                            s_i32_0 = __t59;
                            l122 = s_i32_0;
                            s_i32_0 = l122;
                            s_i32_1 = l122;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l122;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l122;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l122;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l122;
                            l123 = s_i32_0;
                            s_i32_0 = l120;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                            l124 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                            vm.exit_call();
                            let __t60 = __call_res?;
                            s_i32_0 = __t60;
                            l125 = s_i32_0;
                            s_i32_0 = l125;
                            s_i32_1 = l121;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l125;
                            s_i32_1 = l123;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l125;
                            s_i32_1 = l124;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l125;
                            l126 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l126;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                    s_i32_0 = l120;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l127 = s_i32_0;
                    s_i32_0 = l127;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l2;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, s_i32_0, host);
                            vm.exit_call();
                            let __t61 = __call_res?;
                            s_i32_0 = __t61;
                            l128 = s_i32_0;
                            s_i32_0 = l128;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = l128;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l129 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t62 = __call_res?;
                                    s_i32_0 = __t62;
                                    l130 = s_i32_0;
                                    s_i32_0 = l130;
                                    s_i32_1 = l130;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l130;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l130;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l130;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l130;
                                    l131 = s_i32_0;
                                    s_i32_0 = l128;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                                    l132 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t63 = __call_res?;
                                    s_i32_0 = __t63;
                                    l133 = s_i32_0;
                                    s_i32_0 = l133;
                                    s_i32_1 = l129;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l133;
                                    s_i32_1 = l131;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l133;
                                    s_i32_1 = l132;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l133;
                                    l134 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l134;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l128;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l90 = s_i32_0;
                            s_i32_0 = l2;
                            s_i32_1 = l90;
                            s_i32_2 = l65;
                            s_i64_3 = 1116039i64;
                            l135 = s_i64_3;
                            s_i64_3 = 0i64;
                            l136 = s_i64_3;
                            s_i32_3 = 16i32;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_3, host);
                            vm.exit_call();
                            let __t64 = __call_res?;
                            s_i32_3 = __t64;
                            l137 = s_i32_3;
                            s_i32_3 = l137;
                            s_i64_4 = l135;
                            ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
                            s_i32_3 = l137;
                            s_i64_4 = l136;
                            ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
                            s_i32_3 = l137;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                            vm.exit_call();
                            let __t65 = __call_res?;
                            s_i32_0 = __t65;
                            l138 = s_i32_0;
                            s_i32_0 = l138;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = l138;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l139 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t66 = __call_res?;
                                    s_i32_0 = __t66;
                                    l140 = s_i32_0;
                                    s_i32_0 = l140;
                                    s_i32_1 = l140;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l140;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l140;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l140;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l140;
                                    l141 = s_i32_0;
                                    s_i32_0 = l138;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 12u32)?;
                                    l142 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t67 = __call_res?;
                                    s_i32_0 = __t67;
                                    l143 = s_i32_0;
                                    s_i32_0 = l143;
                                    s_i32_1 = l139;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l143;
                                    s_i32_1 = l141;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l143;
                                    s_i32_1 = l142;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l143;
                                    l144 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l144;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l138;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l127 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = l127;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                    s_i64_1 = 0i64;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                    'blk_27: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l2;
                            s_i32_1 = l17;
                            s_i32_2 = l127;
                            s_i32_3 = l90;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
                            vm.exit_call();
                            let __t68 = __call_res?;
                            s_i32_0 = __t68;
                            l145 = s_i32_0;
                            s_i32_0 = l145;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = l145;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l146 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t69 = __call_res?;
                                    s_i32_0 = __t69;
                                    l147 = s_i32_0;
                                    s_i32_0 = l147;
                                    s_i32_1 = l147;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l147;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l147;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = l147;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l147;
                                    l148 = s_i32_0;
                                    s_i32_0 = l145;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l149 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t70 = __call_res?;
                                    s_i32_0 = __t70;
                                    l150 = s_i32_0;
                                    s_i32_0 = l150;
                                    s_i32_1 = l146;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l150;
                                    s_i32_1 = l148;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l150;
                                    s_i32_1 = l149;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l150;
                                    l151 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l151;
                                    return Ok(s_i32_0);
                                } else {
                                }
                            }
                            s_i32_0 = l145;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l152 = s_i32_0;
                            s_i32_0 = l152;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                            l153 = s_i64_0;
                            s_i64_0 = l153;
                            s_i64_1 = 2i64;
                            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l152;
                                    s_i64_1 = 0i64;
                                    s_i64_2 = 1114112i64;
                                    l154 = s_i64_2;
                                    s_i64_2 = 0i64;
                                    vm.deduct_1(host)?;
                                    l155 = s_i64_2;
                                    s_i32_2 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                                    vm.exit_call();
                                    let __t71 = __call_res?;
                                    s_i32_2 = __t71;
                                    l156 = s_i32_2;
                                    s_i32_2 = l156;
                                    s_i64_3 = l154;
                                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                    s_i32_2 = l156;
                                    s_i64_3 = l155;
                                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                    s_i32_2 = l156;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, s_i32_2, host);
                                    vm.exit_call();
                                    let __t72 = __call_res?;
                                    s_i32_0 = __t72;
                                    s_i64_1 = 1116039i64;
                                    l157 = s_i64_1;
                                    s_i64_1 = 0i64;
                                    l158 = s_i64_1;
                                    s_i32_1 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t73 = __call_res?;
                                    s_i32_1 = __t73;
                                    l159 = s_i32_1;
                                    s_i32_1 = l159;
                                    s_i64_2 = l157;
                                    ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                                    s_i32_1 = l159;
                                    s_i64_2 = l158;
                                    ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                                    s_i32_1 = l159;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t74 = __call_res?;
                                    s_i32_0 = __t74;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l152;
                                            s_i64_1 = l153;
                                            s_i64_2 = 1i64;
                                            s_i64_1 = ops::i64_sub(s_i64_1, s_i64_2);
                                            s_i64_2 = 1114112i64;
                                            l160 = s_i64_2;
                                            s_i64_2 = 0i64;
                                            l161 = s_i64_2;
                                            s_i32_2 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                                            vm.exit_call();
                                            let __t75 = __call_res?;
                                            s_i32_2 = __t75;
                                            l162 = s_i32_2;
                                            s_i32_2 = l162;
                                            s_i64_3 = l160;
                                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                                            s_i32_2 = l162;
                                            s_i64_3 = l161;
                                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                                            s_i32_2 = l162;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i64_1, s_i32_2, host);
                                            vm.exit_call();
                                            let __t76 = __call_res?;
                                            s_i32_0 = __t76;
                                            s_i64_1 = 1116040i64;
                                            l163 = s_i64_1;
                                            s_i64_1 = 0i64;
                                            l164 = s_i64_1;
                                            s_i32_1 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
                                            vm.exit_call();
                                            let __t77 = __call_res?;
                                            s_i32_1 = __t77;
                                            l165 = s_i32_1;
                                            s_i32_1 = l165;
                                            s_i64_2 = l163;
                                            ops::i64_store(vm, 0, s_i32_1, 0u32, s_i64_2)?;
                                            s_i32_1 = l165;
                                            s_i64_2 = l164;
                                            ops::i64_store(vm, 0, s_i32_1, 8u32, s_i64_2)?;
                                            s_i32_1 = l165;
                                            vm.enter_call()?;
                                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host);
                                            vm.exit_call();
                                            let __t78 = __call_res?;
                                            s_i32_0 = __t78;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l152;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t79 = __call_res?;
                                    s_i32_0 = __t79;
                                }
                            }
                            l166 = s_i32_0;
                            vm.deduct_1(host)?;
                            s_i32_0 = l166;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 36i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t80 = __call_res?;
                                    s_i32_0 = __t80;
                                    l167 = s_i32_0;
                                    s_i32_0 = l167;
                                    s_i32_1 = l167;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 20i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 20i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i64_1 = 7310593875233369923i64;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l167;
                                    s_i64_1 = 2336921123735937138i64;
                                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 100i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 32u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 105i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 33u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 100i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 34u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 32i32;
                                    ops::i32_store8(vm, 0, s_i32_0, 35u32, s_i32_1)?;
                                    s_i32_0 = l167;
                                    s_i32_1 = 33i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host);
                                    vm.exit_call();
                                    let __t81 = __call_res?;
                                    s_i32_1 = __t81;
                                    l168 = s_i32_1;
                                    s_i32_1 = l168;
                                    s_i32_2 = l168;
                                    s_i32_3 = 16i32;
                                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                                    s_i32_1 = l168;
                                    s_i32_2 = 17i32;
                                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                                    s_i32_1 = l168;
                                    s_i32_2 = 17i32;
                                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                                    s_i32_1 = l168;
                                    s_i32_2 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                                    s_i32_1 = l168;
                                    s_i64_2 = 8388356062057885550i64;
                                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                                    s_i32_1 = l168;
                                    s_i64_2 = 7235433442196873504i64;
                                    ops::i64_store(vm, 0, s_i32_1, 24u32, s_i64_2)?;
                                    s_i32_1 = l168;
                                    s_i32_2 = 32i32;
                                    ops::i32_store8(vm, 0, s_i32_1, 32u32, s_i32_2)?;
                                    s_i32_1 = l168;
                                    s_i32_2 = 31i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_2, host);
                                    vm.exit_call();
                                    let __t82 = __call_res?;
                                    s_i32_2 = __t82;
                                    l169 = s_i32_2;
                                    s_i32_2 = l169;
                                    s_i32_3 = l169;
                                    s_i32_4 = 16i32;
                                    s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
                                    ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 15i32;
                                    ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 15i32;
                                    ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i64_3 = 2327608122520986436i64;
                                    ops::i64_store(vm, 0, s_i32_2, 16u32, s_i64_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 112i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 24u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 114i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 25u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 111i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 26u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 103i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 27u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 114i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 28u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 97i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 29u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    s_i32_3 = 109i32;
                                    ops::i32_store8(vm, 0, s_i32_2, 30u32, s_i32_3)?;
                                    s_i32_2 = l169;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, s_i32_2, host);
                                    vm.exit_call();
                                    let __t83 = __call_res?;
                                    s_i32_1 = __t83;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    let __t84 = __call_res?;
                                    s_i32_0 = __t84;
                                    l170 = s_i32_0;
                                    s_i32_0 = l1;
                                    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                                    s_i32_0 = l170;
                                    let __t85 = s_i32_0;
                                    return dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, __t85, host);
                                } else {
                                }
                            }
                            s_i32_0 = l2;
                            s_i32_1 = l152;
                            vm.enter_call()?;
                            let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t86 = __call_res?;
                            s_i32_0 = __t86;
                            l171 = s_i32_0;
                            s_i32_0 = l171;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                    l172 = s_i32_0;
                                    s_i32_0 = l171;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l173 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t87 = __call_res?;
                                    s_i32_0 = __t87;
                                    l174 = s_i32_0;
                                    s_i32_0 = l174;
                                    s_i32_1 = l174;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l174;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l174;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l174;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l174;
                                    l175 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t88 = __call_res?;
                                    s_i32_0 = __t88;
                                    l176 = s_i32_0;
                                    s_i32_0 = l176;
                                    s_i32_1 = l172;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l176;
                                    s_i32_1 = l173;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l176;
                                    s_i32_1 = l175;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l176;
                                } else {
                                    s_i32_0 = 1i32;
                                    l177 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t89 = __call_res?;
                                    s_i32_0 = __t89;
                                    l178 = s_i32_0;
                                    s_i32_0 = l178;
                                    s_i32_1 = l178;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l178;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l178;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l178;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l178;
                                    l179 = s_i32_0;
                                    s_i32_0 = l171;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l180 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t90 = __call_res?;
                                    s_i32_0 = __t90;
                                    l181 = s_i32_0;
                                    s_i32_0 = l181;
                                    s_i32_1 = l177;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l181;
                                    s_i32_1 = l179;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l181;
                                    s_i32_1 = l180;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l181;
                                }
                            }
                            l182 = s_i32_0;
                            s_i32_0 = l1;
                            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                            s_i32_0 = l182;
                            return Ok(s_i32_0);
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_1 = l17;
    s_i32_2 = l65;
    s_i32_3 = l90;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, host);
    vm.exit_call();
    let __t91 = __call_res?;
    s_i32_0 = __t91;
    l183 = s_i32_0;
    s_i32_0 = l183;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l184 = s_i32_0;
    s_i32_0 = l183;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = l184;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l184;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_34: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l185 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t92 = __call_res?;
            s_i32_0 = __t92;
            l186 = s_i32_0;
            s_i32_0 = l186;
            s_i32_1 = l186;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            vm.deduct_1(host)?;
            s_i32_0 = l186;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l186;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l186;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l186;
            l187 = s_i32_0;
            s_i32_0 = l184;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l188 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t93 = __call_res?;
            s_i32_0 = __t93;
            l189 = s_i32_0;
            s_i32_0 = l189;
            s_i32_1 = l185;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l189;
            s_i32_1 = l187;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l189;
            s_i32_1 = l188;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l189;
            l190 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l190;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_1 = l184;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
    s_i32_2 = l90;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t94 = __call_res?;
    s_i32_0 = __t94;
    l191 = s_i32_0;
    s_i32_0 = l191;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l192 = s_i32_0;
    s_i32_0 = l191;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = l192;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = l192;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_35: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l193 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t95 = __call_res?;
            s_i32_0 = __t95;
            l194 = s_i32_0;
            s_i32_0 = l194;
            s_i32_1 = l194;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l194;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l194;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l194;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l194;
            l195 = s_i32_0;
            s_i32_0 = l192;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l196 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t96 = __call_res?;
            s_i32_0 = __t96;
            l197 = s_i32_0;
            s_i32_0 = l197;
            s_i32_1 = l193;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l197;
            s_i32_1 = l195;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l197;
            s_i32_1 = l196;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l197;
            l198 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l198;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l2;
    s_i32_1 = l192;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
    s_i32_2 = l90;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t97 = __call_res?;
    s_i32_0 = __t97;
    l199 = s_i32_0;
    s_i32_0 = l199;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l200 = s_i32_0;
    s_i32_0 = l200;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_36: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
            l201 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t98 = __call_res?;
            s_i32_0 = __t98;
            l202 = s_i32_0;
            s_i32_0 = l202;
            s_i32_1 = l202;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l202;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l202;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l202;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l202;
            l203 = s_i32_0;
            s_i32_0 = l200;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l204 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
            vm.exit_call();
            let __t99 = __call_res?;
            s_i32_0 = __t99;
            l205 = s_i32_0;
            s_i32_0 = l205;
            s_i32_1 = l201;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l205;
            s_i32_1 = l203;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l205;
            s_i32_1 = l204;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l205;
            l206 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l206;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = 0i32;
    l207 = s_i32_0;
    s_i32_0 = l200;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l208 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t100 = __call_res?;
    s_i32_0 = __t100;
    l209 = s_i32_0;
    s_i32_0 = l209;
    s_i32_1 = l209;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l209;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l209;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l209;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l209;
    l210 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host);
    vm.exit_call();
    let __t101 = __call_res?;
    s_i32_0 = __t101;
    l211 = s_i32_0;
    s_i32_0 = l211;
    s_i32_1 = l207;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l211;
    s_i32_1 = l208;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l211;
    s_i32_1 = l210;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l211;
    l212 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l212;
    return Ok(s_i32_0);
    }

    pub fn f_dbd119a51843(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
            l4 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            let __t2 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t2, host);
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = l5;
            l6 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l6;
            let __t3 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t3, host);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    pub fn f_95c485eed4f7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l1 = s_i32_0;
    s_i32_0 = l0;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l2 = s_i32_0;
    s_i32_0 = l2;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = l3;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l4 = s_i32_0;
            s_i32_0 = l1;
            vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
            s_i32_0 = l4;
            let __t2 = s_i32_0;
            return dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, __t2, host);
        } else {
            s_i32_0 = l2;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l6 = s_i32_0;
            s_i32_0 = l6;
            s_i32_1 = l6;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l6;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    s_i32_0 = l1;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l7;
    return Ok(s_i32_0);
    }

    pub fn f_8db1ea869356(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?)?;
    l2 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l4 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l4;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l4;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l4;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l4;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l4;
    l5 = s_i32_0;
    s_i32_0 = 20i32;
    vm.enter_call()?;
    let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    l6 = s_i32_0;
    s_i32_0 = l6;
    s_i32_1 = l6;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l6;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l6;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l6;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l6;
    s_i32_1 = l5;
    ops::i32_store(vm, 0, s_i32_0, 16u32, s_i32_1)?;
    s_i32_0 = l6;
    l3 = s_i32_0;
    s_i32_0 = l1;
    l7 = s_i32_0;
    s_i32_0 = l7;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = l7;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l9 = s_i32_0;
    s_i32_0 = 0i32;
    l10 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = l10;
            s_i32_1 = l9;
            s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l8;
            s_i32_1 = l10;
            s_i32_2 = 4i32;
            s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                s_i32_0 = l11;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                s_i64_1 = 0i64;
                s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 16i32;
                        vm.enter_call()?;
                        let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_0, host);
                        vm.exit_call();
                        let __t2 = __call_res?;
                        s_i32_0 = __t2;
                        l12 = s_i32_0;
                        s_i32_0 = l12;
                        s_i32_1 = l12;
                        s_i32_2 = 16i32;
                        s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                        ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                        s_i32_0 = l12;
                        s_i32_1 = 0i32;
                        ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                        s_i32_0 = l12;
                        s_i32_1 = 0i32;
                        ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                        s_i32_0 = l12;
                        s_i32_1 = 1i32;
                        ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                        s_i32_0 = l12;
                        l13 = s_i32_0;
                        s_i32_0 = l0;
                        vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
                        s_i32_0 = l13;
                        return Ok(s_i32_0);
                    } else {
                    }
                }
                s_i32_0 = l3;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
                s_i32_1 = l11;
                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                s_i64_0 = ops::i64_mul(s_i64_0, s_i64_1);
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host);
                vm.exit_call();
                let __t3 = __call_res?;
                s_i32_0 = __t3;
                l14 = s_i32_0;
                s_i32_0 = l3;
                l15 = s_i32_0;
                s_i32_0 = l15;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                l16 = s_i32_0;
                s_i32_0 = l15;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                l17 = s_i32_0;
                s_i32_0 = 0i32;
                l18 = s_i32_0;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        s_i32_0 = l18;
                        s_i32_1 = l17;
                        s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                        if s_i32_0 != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = l16;
                        s_i32_1 = l18;
                        s_i32_2 = 4i32;
                        s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                        l19 = s_i32_0;
                        'blk_7: {
                            s_i32_0 = l11;
                            l20 = s_i32_0;
                            s_i32_0 = l20;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = l20;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l22 = s_i32_0;
                            s_i32_0 = 0i32;
                            l23 = s_i32_0;
                            'blk_8: {
                                'blk_9: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_0 = l23;
                                    s_i32_1 = l22;
                                    s_i32_0 = ops::i32_ge_u(s_i32_0, s_i32_1);
                                    if s_i32_0 != 0 {
                                        break 'blk_8;
                                    }
                                    s_i32_0 = l21;
                                    s_i32_1 = l23;
                                    s_i32_2 = 4i32;
                                    s_i32_1 = ops::i32_mul(s_i32_1, s_i32_2);
                                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                    l24 = s_i32_0;
                                    'blk_10: {
                                        s_i32_0 = l14;
                                        s_i32_1 = l19;
                                        s_i32_2 = l24;
                                        l25 = s_i32_2;
                                        s_i32_2 = 20i32;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, s_i32_2, host);
                                        vm.exit_call();
                                        let __t4 = __call_res?;
                                        s_i32_2 = __t4;
                                        l26 = s_i32_2;
                                        s_i32_2 = l26;
                                        s_i32_3 = l26;
                                        s_i32_4 = 16i32;
                                        s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
                                        ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
                                        s_i32_2 = l26;
                                        s_i32_3 = 1i32;
                                        ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
                                        s_i32_2 = l26;
                                        s_i32_3 = 1i32;
                                        ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
                                        s_i32_2 = l26;
                                        s_i32_3 = 1i32;
                                        ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
                                        s_i32_2 = l26;
                                        s_i32_3 = l25;
                                        ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
                                        s_i32_2 = l26;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_1, s_i32_2, host);
                                        vm.exit_call();
                                        let __t5 = __call_res?;
                                        s_i32_1 = __t5;
                                        vm.enter_call()?;
                                        let __call_res = dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host);
                                        vm.exit_call();
                                        __call_res?;
                                    }
                                    s_i32_0 = l23;
                                    s_i32_1 = 1i32;
                                    s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                                    l23 = s_i32_0;
                                    continue 'blk_9;
                                    break 'blk_9;
                                }
                            }
                        }
                        s_i32_0 = l18;
                        s_i32_1 = 1i32;
                        s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
                        l18 = s_i32_0;
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = l14;
                vm.enter_call()?;
                let __call_res = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host);
                vm.exit_call();
                let __t6 = __call_res?;
                s_i32_0 = __t6;
                l3 = s_i32_0;
            }
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_add(s_i32_0, s_i32_1);
            l10 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l3;
    l27 = s_i32_0;
    s_i32_0 = l0;
    vm.set_i32(*g_map.get(0usize).ok_or(WasmTrap::Unreachable)?, s_i32_0)?;
    s_i32_0 = l27;
    return Ok(s_i32_0);
    }

}

pub mod desc_0 {
use super::*;

const FN_0_GLOBALS: &[usize] = &[0usize, 2usize, 1usize];
const FN_0_CALLEES: &[usize] = &[170usize];
const FN_1_GLOBALS: &[usize] = &[3usize, 2usize, 4usize, 5usize, 6usize, 7usize, 8usize, 9usize, 10usize, 11usize, 12usize, 13usize, 14usize, 15usize, 16usize, 17usize, 18usize, 19usize, 20usize, 21usize, 22usize, 23usize, 24usize, 25usize, 26usize, 27usize, 28usize, 29usize, 30usize, 31usize, 32usize, 33usize, 34usize, 35usize, 36usize, 37usize, 38usize, 39usize];
const FN_1_CALLEES: &[usize] = &[170usize];
const FN_2_GLOBALS: &[usize] = &[2usize];
const FN_2_CALLEES: &[usize] = &[0usize, 24usize];
const FN_3_GLOBALS: &[usize] = &[2usize];
const FN_3_CALLEES: &[usize] = &[0usize, 170usize];
const FN_4_GLOBALS: &[usize] = &[2usize];
const FN_4_CALLEES: &[usize] = &[0usize, 170usize];
const FN_5_GLOBALS: &[usize] = &[2usize];
const FN_5_CALLEES: &[usize] = &[0usize, 170usize];
const FN_6_GLOBALS: &[usize] = &[2usize];
const FN_6_CALLEES: &[usize] = &[0usize, 170usize];
const FN_7_GLOBALS: &[usize] = &[2usize];
const FN_7_CALLEES: &[usize] = &[0usize, 34usize, 10usize];
const FN_8_GLOBALS: &[usize] = &[2usize, 17usize];
const FN_8_CALLEES: &[usize] = &[0usize, 153usize];
const FN_9_GLOBALS: &[usize] = &[2usize];
const FN_9_CALLEES: &[usize] = &[0usize, 0usize];
const FN_10_GLOBALS: &[usize] = &[2usize];
const FN_10_CALLEES: &[usize] = &[0usize, 10usize];
const FN_11_GLOBALS: &[usize] = &[2usize];
const FN_11_CALLEES: &[usize] = &[0usize, 154usize];
const FN_12_GLOBALS: &[usize] = &[2usize];
const FN_12_CALLEES: &[usize] = &[0usize, 154usize];
const FN_13_GLOBALS: &[usize] = &[2usize];
const FN_13_CALLEES: &[usize] = &[0usize, 25usize];
const FN_14_GLOBALS: &[usize] = &[2usize];
const FN_14_CALLEES: &[usize] = &[0usize, 153usize];
const FN_15_GLOBALS: &[usize] = &[2usize];
const FN_15_CALLEES: &[usize] = &[0usize, 170usize];
const FN_16_GLOBALS: &[usize] = &[2usize];
const FN_16_CALLEES: &[usize] = &[0usize, 170usize];
const FN_17_GLOBALS: &[usize] = &[2usize];
const FN_17_CALLEES: &[usize] = &[0usize, 170usize];
const FN_18_GLOBALS: &[usize] = &[2usize];
const FN_18_CALLEES: &[usize] = &[0usize, 13usize];
const FN_19_GLOBALS: &[usize] = &[2usize];
const FN_19_CALLEES: &[usize] = &[0usize, 13usize];
const FN_20_GLOBALS: &[usize] = &[2usize];
const FN_20_CALLEES: &[usize] = &[0usize, 13usize];
const FN_21_GLOBALS: &[usize] = &[2usize];
const FN_21_CALLEES: &[usize] = &[0usize];
const FN_22_GLOBALS: &[usize] = &[2usize];
const FN_22_CALLEES: &[usize] = &[0usize, 26usize];
const FN_23_GLOBALS: &[usize] = &[2usize];
const FN_23_CALLEES: &[usize] = &[0usize, 27usize];
const FN_24_GLOBALS: &[usize] = &[2usize];
const FN_24_CALLEES: &[usize] = &[0usize, 0usize, 0usize, 1usize, 1usize, 170usize];
const FN_25_GLOBALS: &[usize] = &[2usize];
const FN_25_CALLEES: &[usize] = &[0usize, 153usize];
const FN_26_GLOBALS: &[usize] = &[2usize];
const FN_26_CALLEES: &[usize] = &[0usize, 154usize];
const FN_27_GLOBALS: &[usize] = &[2usize];
const FN_27_CALLEES: &[usize] = &[0usize, 26usize];
const FN_28_GLOBALS: &[usize] = &[2usize];
const FN_28_CALLEES: &[usize] = &[0usize, 32usize, 155usize, 33usize, 2usize];
const FN_29_GLOBALS: &[usize] = &[2usize];
const FN_29_CALLEES: &[usize] = &[0usize, 33usize, 155usize, 32usize, 2usize];
const FN_30_GLOBALS: &[usize] = &[2usize];
const FN_30_CALLEES: &[usize] = &[0usize, 28usize];
const FN_31_GLOBALS: &[usize] = &[2usize];
const FN_31_CALLEES: &[usize] = &[0usize, 29usize];
const FN_32_GLOBALS: &[usize] = &[2usize];
const FN_32_CALLEES: &[usize] = &[0usize, 30usize];
const FN_33_GLOBALS: &[usize] = &[2usize];
const FN_33_CALLEES: &[usize] = &[0usize, 26usize];
const FN_34_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_34_CALLEES: &[usize] = &[0usize, 34usize, 10usize, 170usize];
const FN_35_GLOBALS: &[usize] = &[2usize];
const FN_35_CALLEES: &[usize] = &[0usize, 31usize, 170usize];
const FN_36_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_36_CALLEES: &[usize] = &[0usize, 5usize, 170usize];
const FN_37_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_37_CALLEES: &[usize] = &[0usize, 0usize, 170usize];
const FN_38_GLOBALS: &[usize] = &[2usize];
const FN_38_CALLEES: &[usize] = &[0usize, 31usize, 170usize];
const FN_39_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_39_CALLEES: &[usize] = &[0usize, 6usize, 35usize, 170usize];
const FN_40_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_40_CALLEES: &[usize] = &[0usize, 170usize, 32usize];
const FN_41_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_41_CALLEES: &[usize] = &[0usize, 170usize, 33usize];
const FN_42_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_42_CALLEES: &[usize] = &[0usize, 10usize, 36usize, 170usize];
const FN_43_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_43_CALLEES: &[usize] = &[0usize, 8usize, 170usize];
const FN_44_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_44_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_45_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_45_CALLEES: &[usize] = &[0usize, 9usize, 170usize];
const FN_46_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_46_CALLEES: &[usize] = &[0usize, 170usize];
const FN_47_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_47_CALLEES: &[usize] = &[0usize, 10usize, 170usize];
const FN_48_GLOBALS: &[usize] = &[2usize, 17usize, 4usize];
const FN_48_CALLEES: &[usize] = &[0usize, 153usize, 170usize, 13usize, 171usize, 0usize, 32usize, 2usize, 10usize, 36usize, 37usize, 156usize];
const FN_49_GLOBALS: &[usize] = &[2usize];
const FN_49_CALLEES: &[usize] = &[0usize];
const FN_50_GLOBALS: &[usize] = &[2usize];
const FN_50_CALLEES: &[usize] = &[0usize, 170usize];
const FN_51_GLOBALS: &[usize] = &[2usize];
const FN_51_CALLEES: &[usize] = &[0usize, 1usize, 155usize, 0usize, 170usize];
const FN_52_GLOBALS: &[usize] = &[2usize];
const FN_52_CALLEES: &[usize] = &[0usize, 0usize, 155usize, 1usize, 170usize];
const FN_53_GLOBALS: &[usize] = &[2usize];
const FN_53_CALLEES: &[usize] = &[0usize, 170usize];
const FN_54_GLOBALS: &[usize] = &[2usize];
const FN_54_CALLEES: &[usize] = &[0usize, 0usize, 170usize];
const FN_55_GLOBALS: &[usize] = &[2usize];
const FN_55_CALLEES: &[usize] = &[0usize, 170usize];
const FN_56_GLOBALS: &[usize] = &[2usize];
const FN_56_CALLEES: &[usize] = &[0usize, 0usize, 155usize];
const FN_57_GLOBALS: &[usize] = &[2usize];
const FN_57_CALLEES: &[usize] = &[0usize, 1usize, 170usize, 155usize];
const FN_58_GLOBALS: &[usize] = &[2usize, 17usize];
const FN_58_CALLEES: &[usize] = &[0usize, 22usize, 25usize, 36usize];
const FN_59_GLOBALS: &[usize] = &[2usize];
const FN_59_CALLEES: &[usize] = &[0usize, 60usize];
const FN_60_GLOBALS: &[usize] = &[2usize];
const FN_60_CALLEES: &[usize] = &[0usize, 170usize];
const FN_61_GLOBALS: &[usize] = &[2usize];
const FN_61_CALLEES: &[usize] = &[0usize, 170usize];
const FN_62_GLOBALS: &[usize] = &[2usize];
const FN_62_CALLEES: &[usize] = &[0usize, 170usize];
const FN_63_GLOBALS: &[usize] = &[2usize];
const FN_63_CALLEES: &[usize] = &[0usize, 170usize];
const FN_64_GLOBALS: &[usize] = &[2usize];
const FN_64_CALLEES: &[usize] = &[0usize, 68usize];
const FN_65_GLOBALS: &[usize] = &[2usize, 22usize, 19usize, 20usize];
const FN_65_CALLEES: &[usize] = &[0usize, 157usize];
const FN_66_GLOBALS: &[usize] = &[2usize, 22usize];
const FN_66_CALLEES: &[usize] = &[0usize, 157usize, 13usize, 6usize, 35usize, 22usize, 1usize, 12usize];
const FN_67_GLOBALS: &[usize] = &[2usize, 19usize];
const FN_67_CALLEES: &[usize] = &[0usize, 157usize];
const FN_68_GLOBALS: &[usize] = &[2usize];
const FN_68_CALLEES: &[usize] = &[0usize, 70usize];
const FN_69_GLOBALS: &[usize] = &[2usize];
const FN_69_CALLEES: &[usize] = &[0usize, 25usize, 2usize];
const FN_70_GLOBALS: &[usize] = &[2usize];
const FN_70_CALLEES: &[usize] = &[0usize, 25usize, 3usize];
const FN_71_GLOBALS: &[usize] = &[2usize];
const FN_71_CALLEES: &[usize] = &[0usize, 61usize];
const FN_72_GLOBALS: &[usize] = &[2usize];
const FN_72_CALLEES: &[usize] = &[0usize, 157usize];
const FN_73_GLOBALS: &[usize] = &[2usize];
const FN_73_CALLEES: &[usize] = &[0usize, 170usize];
const FN_74_GLOBALS: &[usize] = &[2usize];
const FN_74_CALLEES: &[usize] = &[0usize, 2usize];
const FN_75_GLOBALS: &[usize] = &[2usize];
const FN_75_CALLEES: &[usize] = &[0usize, 170usize];
const FN_76_GLOBALS: &[usize] = &[2usize];
const FN_76_CALLEES: &[usize] = &[0usize, 170usize];
const FN_77_GLOBALS: &[usize] = &[2usize];
const FN_77_CALLEES: &[usize] = &[0usize, 170usize];
const FN_78_GLOBALS: &[usize] = &[2usize];
const FN_78_CALLEES: &[usize] = &[0usize, 170usize];
const FN_79_GLOBALS: &[usize] = &[2usize];
const FN_79_CALLEES: &[usize] = &[0usize, 51usize];
const FN_80_GLOBALS: &[usize] = &[2usize];
const FN_80_CALLEES: &[usize] = &[0usize, 51usize];
const FN_81_GLOBALS: &[usize] = &[2usize];
const FN_81_CALLEES: &[usize] = &[0usize, 170usize];
const FN_82_GLOBALS: &[usize] = &[2usize];
const FN_82_CALLEES: &[usize] = &[0usize];
const FN_83_GLOBALS: &[usize] = &[2usize];
const FN_83_CALLEES: &[usize] = &[0usize, 51usize];
const FN_84_GLOBALS: &[usize] = &[2usize];
const FN_84_CALLEES: &[usize] = &[0usize];
const FN_85_GLOBALS: &[usize] = &[2usize];
const FN_85_CALLEES: &[usize] = &[0usize, 62usize];
const FN_86_GLOBALS: &[usize] = &[2usize];
const FN_86_CALLEES: &[usize] = &[0usize, 63usize];
const FN_87_GLOBALS: &[usize] = &[2usize];
const FN_87_CALLEES: &[usize] = &[0usize, 157usize];
const FN_88_GLOBALS: &[usize] = &[2usize];
const FN_88_CALLEES: &[usize] = &[0usize, 27usize];
const FN_89_GLOBALS: &[usize] = &[2usize];
const FN_89_CALLEES: &[usize] = &[0usize, 25usize, 6usize];
const FN_90_GLOBALS: &[usize] = &[2usize];
const FN_90_CALLEES: &[usize] = &[0usize, 43usize, 67usize];
const FN_91_GLOBALS: &[usize] = &[2usize];
const FN_91_CALLEES: &[usize] = &[0usize, 64usize];
const FN_92_GLOBALS: &[usize] = &[2usize];
const FN_92_CALLEES: &[usize] = &[0usize, 65usize];
const FN_93_GLOBALS: &[usize] = &[2usize];
const FN_93_CALLEES: &[usize] = &[0usize, 66usize];
const FN_94_GLOBALS: &[usize] = &[2usize];
const FN_94_CALLEES: &[usize] = &[0usize, 1usize];
const FN_95_GLOBALS: &[usize] = &[2usize];
const FN_95_CALLEES: &[usize] = &[0usize, 67usize];
const FN_96_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_96_CALLEES: &[usize] = &[0usize, 42usize, 68usize, 170usize];
const FN_97_GLOBALS: &[usize] = &[2usize, 22usize, 4usize, 19usize, 20usize, 12usize];
const FN_97_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 13usize, 31usize, 21usize, 22usize, 34usize];
const FN_98_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_98_CALLEES: &[usize] = &[0usize, 21usize, 170usize];
const FN_99_GLOBALS: &[usize] = &[2usize];
const FN_99_CALLEES: &[usize] = &[0usize, 67usize, 22usize, 170usize, 68usize, 70usize];
const FN_100_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_100_CALLEES: &[usize] = &[0usize, 44usize, 69usize, 170usize];
const FN_101_GLOBALS: &[usize] = &[2usize, 19usize, 22usize, 12usize];
const FN_101_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 34usize];
const FN_102_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_102_CALLEES: &[usize] = &[0usize, 170usize, 25usize, 32usize, 21usize];
const FN_103_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_103_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 155usize, 1usize, 2usize];
const FN_104_GLOBALS: &[usize] = &[2usize, 22usize, 12usize];
const FN_104_CALLEES: &[usize] = &[0usize, 45usize, 70usize, 170usize];
const FN_105_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_105_CALLEES: &[usize] = &[0usize, 29usize, 170usize, 11usize];
const FN_106_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_106_CALLEES: &[usize] = &[0usize, 170usize];
const FN_107_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_107_CALLEES: &[usize] = &[0usize, 22usize, 170usize, 25usize];
const FN_108_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_108_CALLEES: &[usize] = &[0usize, 9usize, 170usize];
const FN_109_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_109_CALLEES: &[usize] = &[0usize, 170usize];
const FN_110_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_110_CALLEES: &[usize] = &[0usize, 10usize, 170usize];
const FN_111_GLOBALS: &[usize] = &[2usize, 22usize, 4usize, 19usize, 20usize];
const FN_111_CALLEES: &[usize] = &[0usize, 157usize, 170usize, 13usize, 31usize, 21usize, 22usize, 34usize];
const FN_112_GLOBALS: &[usize] = &[2usize];
const FN_112_CALLEES: &[usize] = &[0usize, 25usize, 34usize, 21usize];
const FN_113_GLOBALS: &[usize] = &[2usize];
const FN_113_CALLEES: &[usize] = &[0usize, 25usize, 35usize, 21usize];
const FN_114_GLOBALS: &[usize] = &[2usize, 22usize];
const FN_114_CALLEES: &[usize] = &[0usize, 70usize];
const FN_115_GLOBALS: &[usize] = &[2usize];
const FN_115_CALLEES: &[usize] = &[0usize, 25usize, 36usize, 21usize];
const FN_116_GLOBALS: &[usize] = &[2usize];
const FN_116_CALLEES: &[usize] = &[0usize, 170usize];
const FN_117_GLOBALS: &[usize] = &[2usize, 25usize];
const FN_117_CALLEES: &[usize] = &[0usize, 96usize, 85usize, 95usize, 97usize];
const FN_118_GLOBALS: &[usize] = &[2usize];
const FN_118_CALLEES: &[usize] = &[0usize];
const FN_119_GLOBALS: &[usize] = &[2usize];
const FN_119_CALLEES: &[usize] = &[0usize, 42usize];
const FN_120_GLOBALS: &[usize] = &[2usize];
const FN_120_CALLEES: &[usize] = &[0usize];
const FN_121_GLOBALS: &[usize] = &[2usize];
const FN_121_CALLEES: &[usize] = &[0usize];
const FN_122_GLOBALS: &[usize] = &[2usize];
const FN_122_CALLEES: &[usize] = &[0usize];
const FN_123_GLOBALS: &[usize] = &[2usize];
const FN_123_CALLEES: &[usize] = &[0usize, 95usize, 172usize];
const FN_124_GLOBALS: &[usize] = &[2usize];
const FN_124_CALLEES: &[usize] = &[0usize, 92usize];
const FN_125_GLOBALS: &[usize] = &[2usize];
const FN_125_CALLEES: &[usize] = &[0usize, 158usize];
const FN_126_GLOBALS: &[usize] = &[2usize, 25usize];
const FN_126_CALLEES: &[usize] = &[0usize, 9usize, 0usize, 170usize];
const FN_127_GLOBALS: &[usize] = &[2usize, 25usize];
const FN_127_CALLEES: &[usize] = &[0usize, 170usize];
const FN_128_GLOBALS: &[usize] = &[2usize];
const FN_128_CALLEES: &[usize] = &[0usize, 37usize];
const FN_129_GLOBALS: &[usize] = &[2usize];
const FN_129_CALLEES: &[usize] = &[0usize, 9usize, 0usize, 170usize, 85usize];
const FN_130_GLOBALS: &[usize] = &[2usize];
const FN_130_CALLEES: &[usize] = &[0usize, 13usize, 39usize, 22usize, 85usize];
const FN_131_GLOBALS: &[usize] = &[2usize];
const FN_131_CALLEES: &[usize] = &[0usize, 4usize, 85usize, 0usize];
const FN_132_GLOBALS: &[usize] = &[2usize];
const FN_132_CALLEES: &[usize] = &[0usize, 5usize];
const FN_133_GLOBALS: &[usize] = &[2usize];
const FN_133_CALLEES: &[usize] = &[0usize, 100usize, 85usize];
const FN_134_GLOBALS: &[usize] = &[2usize];
const FN_134_CALLEES: &[usize] = &[0usize, 76usize];
const FN_135_GLOBALS: &[usize] = &[2usize];
const FN_135_CALLEES: &[usize] = &[0usize, 76usize];
const FN_136_GLOBALS: &[usize] = &[2usize];
const FN_136_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 22usize, 1usize, 9usize, 0usize, 0usize, 1usize, 173usize, 85usize];
const FN_137_GLOBALS: &[usize] = &[2usize];
const FN_137_CALLEES: &[usize] = &[0usize];
const FN_138_GLOBALS: &[usize] = &[2usize];
const FN_138_CALLEES: &[usize] = &[0usize, 76usize];
const FN_139_GLOBALS: &[usize] = &[2usize];
const FN_139_CALLEES: &[usize] = &[0usize, 76usize];
const FN_140_GLOBALS: &[usize] = &[2usize, 25usize];
const FN_140_CALLEES: &[usize] = &[0usize, 51usize, 170usize];
const FN_141_GLOBALS: &[usize] = &[2usize];
const FN_141_CALLEES: &[usize] = &[0usize, 93usize];
const FN_142_GLOBALS: &[usize] = &[2usize];
const FN_142_CALLEES: &[usize] = &[0usize, 98usize, 85usize];
const FN_143_GLOBALS: &[usize] = &[2usize];
const FN_143_CALLEES: &[usize] = &[0usize, 158usize];
const FN_144_GLOBALS: &[usize] = &[2usize, 25usize];
const FN_144_CALLEES: &[usize] = &[0usize, 42usize, 170usize];
const FN_145_GLOBALS: &[usize] = &[2usize];
const FN_145_CALLEES: &[usize] = &[0usize, 94usize];
const FN_146_GLOBALS: &[usize] = &[2usize];
const FN_146_CALLEES: &[usize] = &[0usize, 43usize, 71usize];
const FN_147_GLOBALS: &[usize] = &[2usize];
const FN_147_CALLEES: &[usize] = &[0usize, 94usize];
const FN_148_GLOBALS: &[usize] = &[2usize, 25usize, 4usize];
const FN_148_CALLEES: &[usize] = &[0usize, 42usize, 170usize, 100usize, 85usize];
const FN_149_GLOBALS: &[usize] = &[2usize];
const FN_149_CALLEES: &[usize] = &[0usize, 94usize, 35usize, 71usize, 170usize];
const FN_150_GLOBALS: &[usize] = &[2usize, 22usize, 12usize, 19usize];
const FN_150_CALLEES: &[usize] = &[0usize, 52usize, 170usize, 1usize, 153usize, 26usize, 27usize];
const FN_151_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_151_CALLEES: &[usize] = &[0usize, 44usize, 170usize, 28usize];
const FN_152_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_152_CALLEES: &[usize] = &[0usize, 44usize, 170usize, 29usize];
const FN_153_GLOBALS: &[usize] = &[2usize, 17usize, 12usize];
const FN_153_CALLEES: &[usize] = &[0usize, 170usize, 52usize];
const FN_154_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_154_CALLEES: &[usize] = &[0usize, 47usize, 170usize, 10usize];
const FN_155_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_155_CALLEES: &[usize] = &[0usize, 47usize, 170usize, 11usize];
const FN_156_GLOBALS: &[usize] = &[2usize, 12usize];
const FN_156_CALLEES: &[usize] = &[0usize, 47usize, 170usize, 12usize];
const FN_157_GLOBALS: &[usize] = &[2usize, 25usize, 4usize];
const FN_157_CALLEES: &[usize] = &[0usize, 42usize, 170usize, 100usize, 85usize];
const FN_158_GLOBALS: &[usize] = &[2usize];
const FN_158_CALLEES: &[usize] = &[0usize, 2usize, 23usize, 9usize];
const FN_159_GLOBALS: &[usize] = &[2usize, 17usize];
const FN_159_CALLEES: &[usize] = &[0usize, 170usize, 23usize, 1usize, 1usize];
const FN_160_GLOBALS: &[usize] = &[2usize];
const FN_160_CALLEES: &[usize] = &[0usize, 2usize, 23usize];
const FN_161_GLOBALS: &[usize] = &[2usize];
const FN_161_CALLEES: &[usize] = &[0usize, 1usize, 12usize, 23usize, 9usize, 1usize, 0usize, 173usize];
const FN_162_GLOBALS: &[usize] = &[2usize];
const FN_162_CALLEES: &[usize] = &[0usize, 12usize, 23usize, 1usize, 2usize, 9usize, 1usize, 173usize, 51usize];
const FN_163_GLOBALS: &[usize] = &[2usize];
const FN_163_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 24usize, 23usize, 22usize, 0usize, 9usize, 0usize, 0usize, 173usize, 51usize];
const FN_164_GLOBALS: &[usize] = &[2usize];
const FN_164_CALLEES: &[usize] = &[0usize, 22usize, 2usize, 23usize];
const FN_165_GLOBALS: &[usize] = &[2usize];
const FN_165_CALLEES: &[usize] = &[0usize, 95usize, 170usize, 23usize, 24usize, 2usize, 1usize, 9usize, 0usize, 173usize, 51usize, 1usize, 155usize, 0usize, 0usize, 160usize, 22usize, 161usize, 99usize];
const FN_166_GLOBALS: &[usize] = &[2usize];
const FN_166_CALLEES: &[usize] = &[0usize];
const FN_167_GLOBALS: &[usize] = &[2usize];
const FN_167_CALLEES: &[usize] = &[0usize];
const FN_168_GLOBALS: &[usize] = &[2usize];
const FN_168_CALLEES: &[usize] = &[0usize];
const FN_169_GLOBALS: &[usize] = &[2usize];
const FN_169_CALLEES: &[usize] = &[0usize];
const FN_170_GLOBALS: &[usize] = &[2usize];
const FN_170_CALLEES: &[usize] = &[0usize];
const FN_171_GLOBALS: &[usize] = &[2usize];
const FN_171_CALLEES: &[usize] = &[0usize];
const FN_172_GLOBALS: &[usize] = &[2usize];
const FN_172_CALLEES: &[usize] = &[0usize, 162usize, 163usize, 164usize];
const FN_173_GLOBALS: &[usize] = &[2usize];
const FN_173_CALLEES: &[usize] = &[0usize, 63usize];
const FN_174_GLOBALS: &[usize] = &[2usize];
const FN_174_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_175_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_175_CALLEES: &[usize] = &[0usize, 61usize, 2usize, 9usize];
const FN_176_GLOBALS: &[usize] = &[2usize];
const FN_176_CALLEES: &[usize] = &[0usize, 170usize];
const FN_177_GLOBALS: &[usize] = &[2usize];
const FN_177_CALLEES: &[usize] = &[0usize];
const FN_178_GLOBALS: &[usize] = &[2usize];
const FN_178_CALLEES: &[usize] = &[0usize];
const FN_179_GLOBALS: &[usize] = &[2usize];
const FN_179_CALLEES: &[usize] = &[0usize, 170usize];
const FN_180_GLOBALS: &[usize] = &[2usize];
const FN_180_CALLEES: &[usize] = &[0usize, 1usize, 170usize];
const FN_181_GLOBALS: &[usize] = &[2usize, 27usize];
const FN_181_CALLEES: &[usize] = &[0usize, 62usize, 2usize, 9usize];
const FN_182_GLOBALS: &[usize] = &[2usize];
const FN_182_CALLEES: &[usize] = &[0usize, 1usize];
const FN_183_GLOBALS: &[usize] = &[2usize];
const FN_183_CALLEES: &[usize] = &[0usize, 170usize];
const FN_184_GLOBALS: &[usize] = &[2usize];
const FN_184_CALLEES: &[usize] = &[0usize, 0usize, 13usize, 25usize, 165usize, 170usize, 2usize, 162usize, 163usize, 166usize, 1usize, 0usize, 173usize];
const FN_185_GLOBALS: &[usize] = &[2usize];
const FN_185_CALLEES: &[usize] = &[0usize, 3usize, 170usize, 25usize, 165usize, 1usize, 164usize, 166usize, 167usize, 0usize, 32usize, 2usize, 168usize, 154usize, 13usize, 60usize, 1usize];
const FN_186_GLOBALS: &[usize] = &[2usize, 17usize];
const FN_186_CALLEES: &[usize] = &[0usize, 1usize, 10usize, 170usize, 32usize, 0usize, 2usize];
const FN_187_GLOBALS: &[usize] = &[2usize];
const FN_187_CALLEES: &[usize] = &[0usize, 7usize, 10usize, 3usize, 0usize, 0usize, 173usize];
const FN_188_GLOBALS: &[usize] = &[2usize];
const FN_188_CALLEES: &[usize] = &[0usize, 1usize, 7usize, 0usize, 173usize];
const FN_189_GLOBALS: &[usize] = &[2usize];
const FN_189_CALLEES: &[usize] = &[0usize, 64usize];
const FN_190_GLOBALS: &[usize] = &[2usize];
const FN_190_CALLEES: &[usize] = &[0usize, 65usize, 2usize, 155usize, 154usize, 1usize];
const FN_191_GLOBALS: &[usize] = &[2usize];
const FN_191_CALLEES: &[usize] = &[0usize, 3usize, 170usize, 26usize, 64usize, 1usize];
const FN_192_GLOBALS: &[usize] = &[2usize];
const FN_192_CALLEES: &[usize] = &[0usize, 26usize, 64usize, 170usize, 1usize, 5usize, 68usize, 7usize, 173usize, 155usize, 174usize, 169usize, 167usize, 3usize];
const FN_193_GLOBALS: &[usize] = &[2usize];
const FN_193_CALLEES: &[usize] = &[0usize, 1usize, 3usize, 170usize, 26usize, 64usize, 13usize, 173usize, 2usize];
const FN_194_GLOBALS: &[usize] = &[2usize];
const FN_194_CALLEES: &[usize] = &[0usize, 26usize, 64usize, 170usize, 7usize, 1usize, 173usize, 10usize, 3usize];
const FN_195_GLOBALS: &[usize] = &[2usize];
const FN_195_CALLEES: &[usize] = &[0usize, 1usize, 170usize, 26usize, 64usize, 61usize, 59usize, 7usize, 173usize, 155usize, 174usize, 3usize];
const FN_196_GLOBALS: &[usize] = &[2usize];
const FN_196_CALLEES: &[usize] = &[0usize, 26usize, 71usize, 1usize];
const FN_197_GLOBALS: &[usize] = &[2usize];
const FN_197_CALLEES: &[usize] = &[0usize, 26usize, 64usize, 1usize];
const FN_198_GLOBALS: &[usize] = &[2usize];
const FN_198_CALLEES: &[usize] = &[0usize, 64usize, 63usize, 170usize];
const FN_199_GLOBALS: &[usize] = &[2usize];
const FN_199_CALLEES: &[usize] = &[0usize, 1usize, 0usize, 13usize, 63usize, 2usize, 6usize, 4usize, 25usize, 167usize, 154usize, 169usize, 2usize, 173usize];
const FN_200_GLOBALS: &[usize] = &[2usize];
const FN_200_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_201_GLOBALS: &[usize] = &[2usize];
const FN_201_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 63usize, 2usize, 64usize, 173usize];
const FN_202_GLOBALS: &[usize] = &[2usize];
const FN_202_CALLEES: &[usize] = &[0usize, 1usize, 13usize, 63usize, 2usize, 25usize, 66usize, 64usize, 61usize, 173usize];
const FN_203_GLOBALS: &[usize] = &[2usize];
const FN_203_CALLEES: &[usize] = &[0usize, 72usize, 63usize, 170usize];
const FN_204_GLOBALS: &[usize] = &[2usize, 17usize];
const FN_204_CALLEES: &[usize] = &[0usize, 153usize, 63usize, 58usize, 170usize, 13usize, 2usize, 12usize, 9usize, 154usize, 1usize, 33usize, 2usize, 22usize, 173usize];
const FN_205_GLOBALS: &[usize] = &[2usize];
const FN_205_CALLEES: &[usize] = &[0usize, 0usize, 0usize];
const FN_206_GLOBALS: &[usize] = &[2usize];
const FN_206_CALLEES: &[usize] = &[0usize, 170usize, 10usize, 170usize, 171usize, 7usize, 25usize, 5usize, 0usize, 173usize];
const FN_207_GLOBALS: &[usize] = &[2usize];
const FN_207_CALLEES: &[usize] = &[0usize, 10usize, 3usize, 168usize, 0usize, 155usize, 154usize, 65usize, 2usize, 33usize, 174usize, 169usize];
const FN_208_GLOBALS: &[usize] = &[2usize];
const FN_208_CALLEES: &[usize] = &[0usize, 25usize, 165usize, 164usize, 166usize, 167usize];
const FN_209_GLOBALS: &[usize] = &[2usize];
const FN_209_CALLEES: &[usize] = &[0usize, 60usize];
const FN_210_GLOBALS: &[usize] = &[2usize];
const FN_210_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 26usize, 2usize, 1usize, 173usize, 2usize, 11usize, 172usize];
const FN_211_GLOBALS: &[usize] = &[2usize];
const FN_211_CALLEES: &[usize] = &[0usize, 170usize, 2usize, 0usize, 1usize, 13usize, 4usize, 26usize, 173usize];
const FN_212_GLOBALS: &[usize] = &[2usize];
const FN_212_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 3usize];
const FN_213_GLOBALS: &[usize] = &[2usize];
const FN_213_CALLEES: &[usize] = &[0usize, 11usize, 170usize];
const FN_214_GLOBALS: &[usize] = &[2usize];
const FN_214_CALLEES: &[usize] = &[0usize, 65usize];
const FN_215_GLOBALS: &[usize] = &[2usize];
const FN_215_CALLEES: &[usize] = &[0usize, 26usize, 64usize, 1usize, 1usize, 8usize];
const FN_216_GLOBALS: &[usize] = &[2usize];
const FN_216_CALLEES: &[usize] = &[0usize];
const FN_217_GLOBALS: &[usize] = &[2usize];
const FN_217_CALLEES: &[usize] = &[0usize, 83usize, 13usize, 2usize, 1usize, 2usize, 173usize, 1usize, 11usize, 174usize, 170usize];
const FN_218_GLOBALS: &[usize] = &[2usize];
const FN_218_CALLEES: &[usize] = &[0usize, 107usize];
const FN_219_GLOBALS: &[usize] = &[2usize];
const FN_219_CALLEES: &[usize] = &[0usize, 175usize];
const FN_220_GLOBALS: &[usize] = &[2usize, 6usize];
const FN_220_CALLEES: &[usize] = &[0usize, 69usize, 175usize, 67usize, 170usize, 82usize];
const FN_221_GLOBALS: &[usize] = &[2usize];
const FN_221_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 64usize, 1usize, 2usize, 63usize, 2usize, 11usize, 4usize, 173usize];
const FN_222_GLOBALS: &[usize] = &[2usize, 6usize];
const FN_222_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 64usize, 1usize, 170usize, 2usize, 2usize, 11usize, 4usize, 173usize];
const FN_223_GLOBALS: &[usize] = &[2usize];
const FN_223_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 1usize, 26usize, 64usize];
const FN_224_GLOBALS: &[usize] = &[2usize];
const FN_224_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 64usize, 1usize, 11usize, 2usize, 8usize, 170usize, 173usize];
const FN_225_GLOBALS: &[usize] = &[2usize];
const FN_225_CALLEES: &[usize] = &[0usize, 26usize, 1usize, 13usize, 4usize, 173usize];
const FN_226_GLOBALS: &[usize] = &[2usize];
const FN_226_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 26usize, 64usize, 1usize, 84usize, 0usize, 0usize, 2usize];
const FN_227_GLOBALS: &[usize] = &[2usize];
const FN_227_CALLEES: &[usize] = &[0usize, 64usize];
const FN_228_GLOBALS: &[usize] = &[2usize];
const FN_228_CALLEES: &[usize] = &[0usize, 170usize, 109usize];
const FN_229_GLOBALS: &[usize] = &[2usize];
const FN_229_CALLEES: &[usize] = &[0usize, 170usize, 107usize];
const FN_230_GLOBALS: &[usize] = &[2usize];
const FN_230_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 5usize, 26usize, 1usize, 173usize];
const FN_231_GLOBALS: &[usize] = &[2usize];
const FN_231_CALLEES: &[usize] = &[0usize, 77usize, 170usize, 12usize, 10usize, 36usize];
const FN_232_GLOBALS: &[usize] = &[2usize];
const FN_232_CALLEES: &[usize] = &[0usize, 88usize, 170usize];
const FN_233_GLOBALS: &[usize] = &[2usize];
const FN_233_CALLEES: &[usize] = &[0usize, 170usize, 4usize, 34usize, 76usize];
const FN_234_GLOBALS: &[usize] = &[2usize];
const FN_234_CALLEES: &[usize] = &[0usize, 47usize, 76usize, 170usize];
const FN_235_GLOBALS: &[usize] = &[2usize];
const FN_235_CALLEES: &[usize] = &[0usize, 170usize, 4usize, 24usize, 76usize];
const FN_236_GLOBALS: &[usize] = &[2usize];
const FN_236_CALLEES: &[usize] = &[0usize, 170usize, 4usize, 76usize];
const FN_237_GLOBALS: &[usize] = &[2usize];
const FN_237_CALLEES: &[usize] = &[0usize, 77usize, 170usize, 12usize];
const FN_238_GLOBALS: &[usize] = &[2usize];
const FN_238_CALLEES: &[usize] = &[0usize, 88usize, 170usize];
const FN_239_GLOBALS: &[usize] = &[2usize];
const FN_239_CALLEES: &[usize] = &[0usize, 88usize, 170usize];
const FN_240_GLOBALS: &[usize] = &[2usize];
const FN_240_CALLEES: &[usize] = &[0usize, 88usize, 170usize];
const FN_241_GLOBALS: &[usize] = &[2usize];
const FN_241_CALLEES: &[usize] = &[0usize];
const FN_242_GLOBALS: &[usize] = &[2usize];
const FN_242_CALLEES: &[usize] = &[0usize, 170usize];
const FN_243_GLOBALS: &[usize] = &[2usize];
const FN_243_CALLEES: &[usize] = &[0usize];
const FN_244_GLOBALS: &[usize] = &[2usize];
const FN_244_CALLEES: &[usize] = &[0usize, 67usize, 170usize];
const FN_245_GLOBALS: &[usize] = &[2usize];
const FN_245_CALLEES: &[usize] = &[0usize, 69usize];
const FN_246_GLOBALS: &[usize] = &[2usize];
const FN_246_CALLEES: &[usize] = &[0usize, 88usize, 170usize, 107usize, 175usize, 4usize, 108usize, 81usize];
const FN_247_GLOBALS: &[usize] = &[2usize];
const FN_247_CALLEES: &[usize] = &[0usize, 78usize, 109usize];
const FN_248_GLOBALS: &[usize] = &[2usize];
const FN_248_CALLEES: &[usize] = &[0usize, 170usize, 4usize, 108usize, 175usize, 81usize];
const FN_249_GLOBALS: &[usize] = &[2usize];
const FN_249_CALLEES: &[usize] = &[0usize, 78usize, 110usize];
const FN_250_GLOBALS: &[usize] = &[2usize];
const FN_250_CALLEES: &[usize] = &[0usize, 170usize, 76usize, 13usize, 4usize, 2usize, 173usize, 111usize];
const FN_251_GLOBALS: &[usize] = &[2usize];
const FN_251_CALLEES: &[usize] = &[0usize, 170usize, 153usize, 76usize, 13usize, 11usize, 26usize, 34usize, 2usize, 25usize, 173usize, 111usize];
const FN_252_GLOBALS: &[usize] = &[2usize];
const FN_252_CALLEES: &[usize] = &[0usize, 7usize, 170usize, 77usize, 153usize, 9usize, 11usize, 10usize];
const FN_253_GLOBALS: &[usize] = &[2usize];
const FN_253_CALLEES: &[usize] = &[0usize, 7usize, 170usize, 77usize, 153usize, 9usize, 11usize, 24usize, 76usize, 10usize, 4usize];
const FN_254_GLOBALS: &[usize] = &[2usize];
const FN_254_CALLEES: &[usize] = &[0usize, 13usize, 26usize, 170usize, 2usize, 173usize];
const FN_255_GLOBALS: &[usize] = &[2usize];
const FN_255_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 77usize, 13usize, 11usize, 36usize, 27usize, 24usize];
const FN_256_GLOBALS: &[usize] = &[2usize];
const FN_256_CALLEES: &[usize] = &[0usize, 170usize, 7usize, 77usize, 10usize, 12usize, 36usize, 10usize, 0usize, 9usize];
const FN_257_GLOBALS: &[usize] = &[2usize];
const FN_257_CALLEES: &[usize] = &[0usize, 114usize, 13usize, 4usize, 2usize, 173usize];
const FN_258_GLOBALS: &[usize] = &[2usize];
const FN_258_CALLEES: &[usize] = &[0usize, 115usize, 13usize, 4usize, 2usize, 173usize];
const FN_259_GLOBALS: &[usize] = &[2usize];
const FN_259_CALLEES: &[usize] = &[0usize, 7usize, 77usize, 170usize, 11usize, 12usize, 3usize, 173usize];
const FN_260_GLOBALS: &[usize] = &[2usize];
const FN_260_CALLEES: &[usize] = &[0usize, 26usize, 170usize];
const FN_261_GLOBALS: &[usize] = &[2usize];
const FN_261_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_262_GLOBALS: &[usize] = &[2usize];
const FN_262_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 2usize, 173usize];
const FN_263_GLOBALS: &[usize] = &[2usize];
const FN_263_CALLEES: &[usize] = &[0usize, 77usize, 170usize, 10usize, 7usize, 3usize, 114usize, 5usize, 173usize, 36usize];
const FN_264_GLOBALS: &[usize] = &[2usize];
const FN_264_CALLEES: &[usize] = &[0usize, 170usize, 153usize, 7usize, 11usize, 26usize, 12usize, 3usize, 25usize, 173usize, 1usize];
const FN_265_GLOBALS: &[usize] = &[2usize, 34usize, 33usize];
const FN_265_CALLEES: &[usize] = &[0usize, 77usize, 10usize, 12usize];
const FN_266_GLOBALS: &[usize] = &[2usize];
const FN_266_CALLEES: &[usize] = &[0usize, 77usize, 0usize];
const FN_267_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_267_CALLEES: &[usize] = &[0usize, 64usize, 59usize, 77usize, 117usize];
const FN_268_GLOBALS: &[usize] = &[2usize, 34usize, 33usize];
const FN_268_CALLEES: &[usize] = &[0usize, 10usize, 12usize];
const FN_269_GLOBALS: &[usize] = &[2usize];
const FN_269_CALLEES: &[usize] = &[0usize, 1usize, 162usize, 163usize, 164usize];
const FN_270_GLOBALS: &[usize] = &[2usize];
const FN_270_CALLEES: &[usize] = &[0usize, 173usize];
const FN_271_GLOBALS: &[usize] = &[2usize];
const FN_271_CALLEES: &[usize] = &[0usize, 153usize];
const FN_272_GLOBALS: &[usize] = &[2usize];
const FN_272_CALLEES: &[usize] = &[0usize, 118usize];
const FN_273_GLOBALS: &[usize] = &[2usize];
const FN_273_CALLEES: &[usize] = &[0usize, 0usize];
const FN_274_GLOBALS: &[usize] = &[2usize];
const FN_274_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 170usize, 114usize];
const FN_275_GLOBALS: &[usize] = &[2usize];
const FN_275_CALLEES: &[usize] = &[0usize, 4usize, 26usize, 170usize, 114usize, 13usize, 4usize, 2usize, 173usize, 1usize];
const FN_276_GLOBALS: &[usize] = &[2usize];
const FN_276_CALLEES: &[usize] = &[0usize, 25usize, 170usize];
const FN_277_GLOBALS: &[usize] = &[2usize];
const FN_277_CALLEES: &[usize] = &[0usize, 1usize, 166usize];
const FN_278_GLOBALS: &[usize] = &[2usize];
const FN_278_CALLEES: &[usize] = &[0usize, 13usize, 93usize, 2usize, 173usize];
const FN_279_GLOBALS: &[usize] = &[2usize];
const FN_279_CALLEES: &[usize] = &[0usize, 119usize, 13usize, 170usize, 2usize, 173usize, 173usize];
const FN_280_GLOBALS: &[usize] = &[2usize];
const FN_280_CALLEES: &[usize] = &[0usize, 13usize, 64usize, 170usize, 2usize, 173usize];
const FN_281_GLOBALS: &[usize] = &[2usize];
const FN_281_CALLEES: &[usize] = &[0usize, 3usize, 170usize, 173usize, 7usize, 77usize, 11usize, 13usize, 12usize, 3usize, 173usize];
const FN_282_GLOBALS: &[usize] = &[2usize];
const FN_282_CALLEES: &[usize] = &[0usize, 170usize, 120usize];
const FN_283_GLOBALS: &[usize] = &[2usize];
const FN_283_CALLEES: &[usize] = &[0usize, 64usize];
const FN_284_GLOBALS: &[usize] = &[2usize];
const FN_284_CALLEES: &[usize] = &[0usize, 10usize, 53usize];
const FN_285_GLOBALS: &[usize] = &[2usize];
const FN_285_CALLEES: &[usize] = &[0usize, 10usize, 54usize];
const FN_286_GLOBALS: &[usize] = &[2usize];
const FN_286_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_287_GLOBALS: &[usize] = &[2usize];
const FN_287_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_288_GLOBALS: &[usize] = &[2usize];
const FN_288_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_289_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_289_CALLEES: &[usize] = &[0usize, 64usize, 55usize];
const FN_290_GLOBALS: &[usize] = &[2usize];
const FN_290_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_291_GLOBALS: &[usize] = &[2usize];
const FN_291_CALLEES: &[usize] = &[0usize, 10usize, 170usize, 176usize];
const FN_292_GLOBALS: &[usize] = &[2usize];
const FN_292_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_293_GLOBALS: &[usize] = &[2usize, 26usize, 32usize];
const FN_293_CALLEES: &[usize] = &[0usize, 64usize, 59usize, 77usize, 10usize];
const FN_294_GLOBALS: &[usize] = &[2usize];
const FN_294_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_295_GLOBALS: &[usize] = &[2usize];
const FN_295_CALLEES: &[usize] = &[0usize, 64usize];
const FN_296_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_296_CALLEES: &[usize] = &[0usize, 64usize, 56usize];
const FN_297_GLOBALS: &[usize] = &[2usize];
const FN_297_CALLEES: &[usize] = &[0usize, 7usize, 77usize, 170usize, 11usize, 12usize, 3usize, 173usize, 1usize, 164usize, 10usize, 118usize, 103usize];
const FN_298_GLOBALS: &[usize] = &[2usize];
const FN_298_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 170usize, 120usize, 77usize, 117usize];
const FN_299_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_299_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 2usize, 0usize, 102usize, 59usize, 101usize];
const FN_300_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_300_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 120usize, 170usize, 59usize, 13usize, 2usize, 173usize];
const FN_301_GLOBALS: &[usize] = &[2usize];
const FN_301_CALLEES: &[usize] = &[0usize, 170usize, 170usize, 120usize, 0usize, 173usize, 3usize, 13usize, 2usize, 173usize];
const FN_302_GLOBALS: &[usize] = &[2usize];
const FN_302_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_303_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_303_CALLEES: &[usize] = &[0usize, 64usize, 170usize, 0usize, 173usize];
const FN_304_GLOBALS: &[usize] = &[2usize];
const FN_304_CALLEES: &[usize] = &[0usize, 2usize, 11usize, 170usize];
const FN_305_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_305_CALLEES: &[usize] = &[0usize, 64usize];
const FN_306_GLOBALS: &[usize] = &[2usize];
const FN_306_CALLEES: &[usize] = &[0usize, 140usize, 170usize, 0usize, 64usize];
const FN_307_GLOBALS: &[usize] = &[2usize];
const FN_307_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 135usize];
const FN_308_GLOBALS: &[usize] = &[2usize];
const FN_308_CALLEES: &[usize] = &[0usize, 7usize, 77usize, 145usize, 3usize, 10usize, 146usize, 119usize, 173usize];
const FN_309_GLOBALS: &[usize] = &[2usize, 37usize, 39usize, 38usize];
const FN_309_CALLEES: &[usize] = &[0usize, 11usize, 10usize, 12usize];
const FN_310_GLOBALS: &[usize] = &[2usize];
const FN_310_CALLEES: &[usize] = &[0usize, 174usize, 170usize];
const FN_311_GLOBALS: &[usize] = &[2usize];
const FN_311_CALLEES: &[usize] = &[0usize, 170usize, 160usize];
const FN_312_GLOBALS: &[usize] = &[2usize];
const FN_312_CALLEES: &[usize] = &[0usize, 121usize, 147usize];
const FN_313_GLOBALS: &[usize] = &[2usize];
const FN_313_CALLEES: &[usize] = &[0usize, 79usize, 170usize, 176usize, 120usize, 10usize, 67usize, 170usize, 75usize];
const FN_314_GLOBALS: &[usize] = &[2usize, 36usize];
const FN_314_CALLEES: &[usize] = &[0usize, 13usize, 77usize, 2usize, 170usize, 27usize, 76usize, 2usize, 114usize, 110usize, 3usize, 0usize];
const FN_315_GLOBALS: &[usize] = &[2usize];
const FN_315_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 77usize, 117usize, 3usize];
const FN_316_GLOBALS: &[usize] = &[2usize];
const FN_316_CALLEES: &[usize] = &[0usize, 173usize, 170usize, 77usize, 13usize, 2usize, 27usize, 76usize, 2usize, 114usize, 110usize, 3usize, 0usize];
const FN_317_GLOBALS: &[usize] = &[2usize];
const FN_317_CALLEES: &[usize] = &[0usize, 170usize, 67usize, 120usize];
const FN_318_GLOBALS: &[usize] = &[2usize];
const FN_318_CALLEES: &[usize] = &[0usize, 166usize, 170usize, 67usize, 120usize];
const FN_319_GLOBALS: &[usize] = &[2usize, 36usize];
const FN_319_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 2usize, 173usize];
const FN_320_GLOBALS: &[usize] = &[2usize];
const FN_320_CALLEES: &[usize] = &[0usize, 76usize, 170usize, 9usize, 77usize, 117usize, 127usize, 164usize, 112usize, 118usize];
const FN_321_GLOBALS: &[usize] = &[2usize];
const FN_321_CALLEES: &[usize] = &[0usize, 5usize, 147usize];
const FN_322_GLOBALS: &[usize] = &[2usize];
const FN_322_CALLEES: &[usize] = &[0usize, 170usize, 104usize, 69usize, 7usize, 5usize, 173usize, 121usize];
const FN_323_GLOBALS: &[usize] = &[2usize];
const FN_323_CALLEES: &[usize] = &[0usize, 7usize, 147usize];
const FN_324_GLOBALS: &[usize] = &[2usize];
const FN_324_CALLEES: &[usize] = &[0usize, 133usize, 123usize, 170usize, 69usize, 5usize];
fn bound_adapter_325(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_325(vm, p0, p1, p2, host)
}

const FN_326_GLOBALS: &[usize] = &[2usize];
const FN_326_CALLEES: &[usize] = &[0usize, 151usize, 170usize, 0usize];
const FN_327_GLOBALS: &[usize] = &[2usize];
const FN_327_CALLEES: &[usize] = &[0usize, 170usize, 76usize, 0usize];
const FN_328_GLOBALS: &[usize] = &[2usize];
const FN_328_CALLEES: &[usize] = &[0usize, 117usize, 128usize, 164usize, 170usize, 0usize, 173usize, 76usize, 1usize, 0usize];
const FN_329_GLOBALS: &[usize] = &[2usize, 37usize];
const FN_329_CALLEES: &[usize] = &[0usize, 77usize, 12usize, 170usize, 10usize, 149usize, 0usize, 117usize, 0usize, 135usize];
const FN_330_GLOBALS: &[usize] = &[2usize];
const FN_330_CALLEES: &[usize] = &[0usize, 0usize, 170usize];
const FN_331_GLOBALS: &[usize] = &[2usize, 39usize, 38usize];
const FN_331_CALLEES: &[usize] = &[0usize, 170usize, 12usize, 10usize, 153usize, 0usize];
const FN_332_GLOBALS: &[usize] = &[2usize];
const FN_332_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 120usize, 0usize, 2usize, 170usize, 173usize, 116usize, 77usize, 127usize, 164usize, 129usize, 13usize, 128usize, 64usize, 143usize, 115usize, 8usize];
const FN_333_GLOBALS: &[usize] = &[2usize];
const FN_333_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 13usize, 76usize, 2usize, 173usize];
const FN_334_GLOBALS: &[usize] = &[2usize];
const FN_334_CALLEES: &[usize] = &[0usize, 128usize, 166usize, 170usize, 8usize];
const FN_335_GLOBALS: &[usize] = &[2usize];
const FN_335_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 76usize, 173usize, 173usize, 136usize, 0usize, 3usize, 120usize];
const FN_336_GLOBALS: &[usize] = &[2usize];
const FN_336_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 76usize, 173usize, 173usize, 69usize, 79usize, 176usize, 120usize, 10usize, 67usize, 170usize, 75usize];
const FN_337_GLOBALS: &[usize] = &[2usize];
const FN_337_CALLEES: &[usize] = &[0usize, 170usize, 13usize, 2usize, 4usize, 173usize, 136usize, 0usize, 173usize, 170usize, 120usize, 77usize];
const FN_338_GLOBALS: &[usize] = &[2usize];
const FN_338_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 11usize, 4usize, 173usize, 136usize, 0usize, 173usize, 120usize, 77usize, 170usize, 14usize];
const FN_339_GLOBALS: &[usize] = &[2usize];
const FN_339_CALLEES: &[usize] = &[0usize, 170usize, 136usize, 0usize, 173usize, 120usize, 77usize];
const FN_340_GLOBALS: &[usize] = &[2usize];
const FN_340_CALLEES: &[usize] = &[0usize, 170usize, 9usize, 77usize, 117usize, 127usize, 164usize, 122usize, 118usize];
const FN_341_GLOBALS: &[usize] = &[2usize];
const FN_341_CALLEES: &[usize] = &[0usize, 170usize, 76usize, 0usize, 77usize, 117usize, 127usize, 164usize, 122usize, 118usize];
const FN_342_GLOBALS: &[usize] = &[2usize];
const FN_342_CALLEES: &[usize] = &[0usize, 170usize, 9usize, 124usize, 77usize, 117usize, 128usize, 164usize, 139usize, 8usize, 142usize, 140usize, 0usize, 64usize];
const FN_343_GLOBALS: &[usize] = &[2usize];
const FN_343_CALLEES: &[usize] = &[0usize, 170usize, 12usize];
const FN_344_GLOBALS: &[usize] = &[2usize];
const FN_344_CALLEES: &[usize] = &[0usize, 140usize, 170usize, 170usize, 120usize, 0usize, 173usize, 77usize, 13usize, 2usize, 13usize, 2usize, 11usize, 4usize, 173usize, 11usize, 150usize, 26usize, 11usize];
const FN_345_GLOBALS: &[usize] = &[2usize];
const FN_345_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 77usize, 153usize, 2usize, 173usize];
const FN_346_GLOBALS: &[usize] = &[2usize];
const FN_346_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 9usize, 124usize, 77usize, 117usize, 127usize, 164usize, 0usize, 153usize, 2usize, 173usize];
const FN_347_GLOBALS: &[usize] = &[2usize];
const FN_347_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 130usize, 117usize, 110usize, 76usize, 0usize, 77usize, 127usize, 164usize, 0usize, 173usize, 124usize, 153usize, 2usize, 173usize];
const FN_348_GLOBALS: &[usize] = &[2usize];
const FN_348_CALLEES: &[usize] = &[0usize, 77usize, 114usize, 170usize, 128usize, 166usize, 0usize, 64usize, 143usize, 129usize, 127usize, 128usize, 110usize, 13usize, 164usize, 14usize];
const FN_349_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_349_CALLEES: &[usize] = &[0usize, 0usize, 170usize, 0usize, 59usize, 64usize, 0usize];
const FN_350_GLOBALS: &[usize] = &[2usize];
const FN_350_CALLEES: &[usize] = &[0usize, 0usize, 170usize, 0usize];
fn bound_adapter_351(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_351(vm, p0, p1, p2, p3, p4, host)
}

const FN_352_GLOBALS: &[usize] = &[2usize, 26usize, 30usize, 34usize];
const FN_352_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 54usize, 59usize, 53usize, 77usize, 117usize, 10usize, 13usize];
fn bound_adapter_353(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_353(vm, p0, p1, p2, p3, p4, host)
}

const FN_354_GLOBALS: &[usize] = &[2usize];
const FN_354_CALLEES: &[usize] = &[0usize, 76usize, 170usize, 9usize, 77usize, 117usize, 127usize, 164usize, 122usize, 152usize];
const FN_355_GLOBALS: &[usize] = &[2usize];
const FN_355_CALLEES: &[usize] = &[0usize, 3usize, 2usize, 170usize, 69usize, 79usize, 176usize, 120usize, 67usize, 131usize, 0usize];
const FN_356_GLOBALS: &[usize] = &[2usize];
const FN_356_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 170usize, 173usize, 2usize, 173usize];
const FN_357_GLOBALS: &[usize] = &[2usize];
const FN_357_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize];
const FN_358_GLOBALS: &[usize] = &[2usize];
const FN_358_CALLEES: &[usize] = &[0usize, 77usize, 114usize, 170usize, 110usize, 9usize, 124usize, 117usize, 15usize, 164usize];
const FN_359_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_359_CALLEES: &[usize] = &[0usize, 115usize, 170usize, 13usize, 0usize, 64usize, 2usize, 116usize, 77usize, 114usize, 8usize, 164usize, 13usize, 4usize, 173usize];
const FN_360_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_360_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 64usize, 2usize, 59usize, 173usize];
const FN_361_GLOBALS: &[usize] = &[2usize];
const FN_361_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_362_GLOBALS: &[usize] = &[2usize];
const FN_362_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize];
const FN_363_GLOBALS: &[usize] = &[2usize];
const FN_363_CALLEES: &[usize] = &[0usize, 114usize, 170usize, 120usize, 133usize, 148usize, 166usize, 110usize, 15usize, 0usize];
fn bound_adapter_364(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_364(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_365_GLOBALS: &[usize] = &[2usize];
const FN_365_CALLEES: &[usize] = &[0usize, 1usize, 164usize];
const FN_366_GLOBALS: &[usize] = &[2usize];
const FN_366_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 112usize];
const FN_367_GLOBALS: &[usize] = &[2usize];
const FN_367_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 13usize, 4usize, 2usize, 173usize, 1usize];
const FN_368_GLOBALS: &[usize] = &[2usize];
const FN_368_CALLEES: &[usize] = &[0usize, 129usize, 164usize, 170usize, 166usize, 132usize, 67usize, 120usize, 133usize, 8usize, 142usize, 143usize, 141usize, 0usize, 173usize, 12usize];
const FN_369_GLOBALS: &[usize] = &[2usize];
const FN_369_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 11usize];
const FN_370_GLOBALS: &[usize] = &[2usize];
const FN_370_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 119usize, 4usize, 173usize, 173usize];
const FN_371_GLOBALS: &[usize] = &[2usize];
const FN_371_CALLEES: &[usize] = &[0usize, 154usize, 170usize, 17usize, 18usize, 155usize, 19usize];
const FN_372_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_372_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 28usize, 2usize, 64usize, 56usize, 29usize, 173usize, 9usize, 77usize, 117usize, 76usize, 0usize, 127usize, 164usize, 166usize, 143usize, 141usize, 0usize, 173usize, 4usize, 128usize, 27usize, 112usize];
const FN_373_GLOBALS: &[usize] = &[2usize];
const FN_373_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 1usize, 170usize, 2usize, 173usize];
const FN_374_GLOBALS: &[usize] = &[2usize];
const FN_374_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 117usize, 115usize, 111usize, 2usize, 116usize, 27usize, 156usize, 20usize, 4usize, 173usize];
const FN_375_GLOBALS: &[usize] = &[2usize];
const FN_375_CALLEES: &[usize] = &[0usize, 157usize, 5usize, 4usize, 26usize, 170usize, 0usize, 4usize, 0usize, 28usize, 30usize, 2usize, 13usize, 29usize, 2usize, 173usize, 138usize];
const FN_376_GLOBALS: &[usize] = &[2usize];
const FN_376_CALLEES: &[usize] = &[0usize, 158usize, 28usize, 13usize, 29usize, 170usize, 26usize, 14usize, 30usize, 2usize, 0usize, 173usize, 2usize, 111usize, 138usize];
const FN_377_GLOBALS: &[usize] = &[2usize];
const FN_377_CALLEES: &[usize] = &[0usize, 0usize, 139usize, 13usize, 140usize, 141usize, 3usize, 170usize, 2usize, 173usize, 157usize, 28usize, 29usize, 26usize, 2usize, 4usize];
const FN_378_GLOBALS: &[usize] = &[2usize];
const FN_378_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 0usize, 11usize, 16usize, 159usize, 13usize, 2usize, 4usize, 17usize, 5usize, 6usize, 7usize, 173usize];
const FN_379_GLOBALS: &[usize] = &[2usize];
const FN_379_CALLEES: &[usize] = &[0usize, 159usize, 142usize, 170usize, 13usize, 31usize, 76usize, 0usize, 77usize, 117usize, 128usize, 164usize, 166usize, 0usize, 173usize, 10usize, 140usize, 64usize, 132usize, 6usize, 4usize, 4usize, 27usize, 114usize, 4usize, 2usize, 173usize, 1usize, 160usize, 111usize, 140usize];
const FN_380_GLOBALS: &[usize] = &[2usize];
const FN_380_CALLEES: &[usize] = &[0usize, 13usize, 1usize, 164usize, 10usize, 170usize, 2usize, 173usize];
const FN_381_GLOBALS: &[usize] = &[2usize];
const FN_381_CALLEES: &[usize] = &[0usize, 116usize, 170usize, 76usize, 143usize, 159usize, 10usize, 164usize, 166usize, 140usize, 0usize, 64usize, 117usize, 128usize, 131usize, 6usize, 4usize, 13usize, 7usize, 5usize, 113usize, 173usize, 2usize];
const FN_382_GLOBALS: &[usize] = &[2usize];
const FN_382_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 26usize, 4usize, 27usize, 4usize, 173usize, 1usize, 28usize, 14usize, 118usize, 115usize, 144usize, 29usize, 2usize, 0usize, 153usize];
const FN_383_GLOBALS: &[usize] = &[2usize];
const FN_383_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 116usize, 26usize, 170usize, 145usize, 29usize, 2usize, 0usize, 4usize, 173usize];
const FN_384_GLOBALS: &[usize] = &[2usize];
const FN_384_CALLEES: &[usize] = &[0usize, 28usize, 14usize, 26usize, 170usize, 29usize, 2usize, 0usize, 4usize, 173usize];
const FN_385_GLOBALS: &[usize] = &[2usize];
const FN_385_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 0usize, 117usize, 111usize, 116usize, 2usize, 173usize, 170usize];
const FN_386_GLOBALS: &[usize] = &[2usize];
const FN_386_CALLEES: &[usize] = &[0usize, 157usize, 13usize, 28usize, 2usize, 170usize, 14usize, 0usize, 4usize, 26usize, 29usize, 173usize, 2usize];
const FN_387_GLOBALS: &[usize] = &[2usize];
const FN_387_CALLEES: &[usize] = &[0usize, 0usize, 117usize, 116usize, 114usize];
const FN_388_GLOBALS: &[usize] = &[2usize];
const FN_388_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 170usize, 0usize, 173usize, 0usize, 11usize, 16usize, 159usize, 118usize, 27usize, 112usize, 2usize, 4usize, 173usize];
const FN_389_GLOBALS: &[usize] = &[2usize];
const FN_389_CALLEES: &[usize] = &[0usize, 160usize, 13usize, 116usize, 161usize, 4usize, 173usize];
const FN_390_GLOBALS: &[usize] = &[2usize];
const FN_390_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 7usize, 4usize, 173usize];
const FN_391_GLOBALS: &[usize] = &[2usize];
const FN_391_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 13usize, 3usize, 7usize, 77usize, 12usize, 3usize, 173usize, 2usize];
const FN_392_GLOBALS: &[usize] = &[2usize];
const FN_392_CALLEES: &[usize] = &[0usize, 7usize, 3usize, 26usize, 170usize, 5usize, 173usize];
const FN_393_GLOBALS: &[usize] = &[2usize];
const FN_393_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 77usize];
const FN_394_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_394_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 64usize, 2usize, 0usize, 102usize, 17usize, 2usize, 59usize, 101usize, 173usize];
const FN_395_GLOBALS: &[usize] = &[2usize];
const FN_395_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 0usize, 64usize, 2usize, 0usize, 17usize, 153usize, 2usize, 3usize, 4usize, 173usize];
const FN_396_GLOBALS: &[usize] = &[2usize];
const FN_396_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 64usize, 0usize, 18usize, 3usize, 8usize, 4usize];
const FN_397_GLOBALS: &[usize] = &[2usize];
const FN_397_CALLEES: &[usize] = &[0usize, 13usize, 119usize, 170usize, 104usize, 130usize, 2usize, 173usize, 177usize, 7usize, 110usize];
const FN_398_GLOBALS: &[usize] = &[2usize];
const FN_398_CALLEES: &[usize] = &[0usize, 140usize, 170usize, 0usize, 64usize, 2usize, 3usize, 118usize, 7usize, 5usize, 113usize, 173usize, 13usize, 2usize, 72usize, 4usize, 11usize, 74usize];
const FN_399_GLOBALS: &[usize] = &[2usize];
const FN_399_CALLEES: &[usize] = &[0usize, 140usize, 170usize, 0usize, 173usize, 1usize, 2usize, 16usize, 0usize, 11usize, 162usize, 19usize, 5usize, 114usize, 110usize, 7usize, 6usize];
const FN_400_GLOBALS: &[usize] = &[2usize];
const FN_400_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 170usize, 165usize, 164usize, 13usize, 1usize, 173usize];
const FN_401_GLOBALS: &[usize] = &[2usize];
const FN_401_CALLEES: &[usize] = &[0usize, 170usize, 9usize, 76usize, 0usize, 77usize, 117usize, 127usize, 164usize, 16usize];
const FN_402_GLOBALS: &[usize] = &[2usize];
const FN_402_CALLEES: &[usize] = &[0usize, 118usize];
const FN_403_GLOBALS: &[usize] = &[2usize];
const FN_403_CALLEES: &[usize] = &[0usize, 114usize];
const FN_404_GLOBALS: &[usize] = &[2usize];
const FN_404_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 13usize, 2usize, 11usize, 4usize, 173usize];
const FN_405_GLOBALS: &[usize] = &[2usize];
const FN_405_CALLEES: &[usize] = &[0usize, 13usize, 170usize, 2usize, 165usize, 164usize, 26usize, 11usize, 76usize, 119usize, 104usize, 4usize, 173usize];
const FN_406_GLOBALS: &[usize] = &[2usize];
const FN_406_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 64usize, 0usize, 4usize, 17usize];
const FN_407_GLOBALS: &[usize] = &[2usize];
const FN_407_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 17usize];
const FN_408_GLOBALS: &[usize] = &[2usize];
const FN_408_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 2usize, 0usize];
const FN_409_GLOBALS: &[usize] = &[2usize];
const FN_409_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 173usize, 18usize, 3usize, 4usize, 2usize, 0usize, 13usize, 11usize, 4usize, 173usize];
const FN_410_GLOBALS: &[usize] = &[2usize];
const FN_410_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 173usize, 18usize, 3usize, 4usize];
const FN_411_GLOBALS: &[usize] = &[2usize];
const FN_411_CALLEES: &[usize] = &[0usize, 140usize, 170usize, 0usize, 64usize, 16usize, 137usize, 164usize, 4usize, 6usize, 5usize];
const FN_412_GLOBALS: &[usize] = &[2usize];
const FN_412_CALLEES: &[usize] = &[0usize, 170usize, 164usize, 64usize, 163usize, 133usize, 170usize, 120usize, 153usize, 16usize, 137usize, 5usize, 7usize, 4usize];
const FN_413_GLOBALS: &[usize] = &[2usize];
const FN_413_CALLEES: &[usize] = &[0usize, 122usize, 170usize, 0usize, 13usize, 76usize, 130usize, 116usize, 117usize, 0usize, 77usize, 117usize, 128usize, 164usize, 166usize, 0usize, 64usize, 0usize, 147usize, 2usize, 173usize, 148usize, 164usize, 146usize];
const FN_414_GLOBALS: &[usize] = &[2usize];
const FN_414_CALLEES: &[usize] = &[0usize, 170usize, 122usize, 13usize, 14usize, 2usize, 0usize, 27usize, 153usize, 77usize, 173usize, 0usize, 147usize, 148usize, 164usize, 146usize, 164usize, 114usize, 4usize, 26usize];
const FN_415_GLOBALS: &[usize] = &[2usize];
const FN_415_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 13usize, 77usize, 27usize, 153usize, 2usize, 76usize, 26usize, 117usize, 128usize, 164usize, 166usize, 0usize, 173usize, 173usize];
const FN_416_GLOBALS: &[usize] = &[2usize];
const FN_416_CALLEES: &[usize] = &[0usize, 170usize, 133usize, 164usize, 10usize];
const FN_417_GLOBALS: &[usize] = &[2usize];
const FN_417_CALLEES: &[usize] = &[0usize, 77usize, 170usize, 13usize, 11usize, 0usize, 117usize, 127usize, 164usize, 138usize, 9usize, 0usize, 173usize, 13usize];
const FN_418_GLOBALS: &[usize] = &[2usize];
const FN_418_CALLEES: &[usize] = &[0usize, 170usize, 1usize, 9usize, 149usize];
const FN_419_GLOBALS: &[usize] = &[2usize];
const FN_419_CALLEES: &[usize] = &[0usize, 13usize, 4usize, 27usize, 170usize, 13usize, 1usize, 173usize];
const FN_420_GLOBALS: &[usize] = &[2usize];
const FN_420_CALLEES: &[usize] = &[0usize, 170usize, 76usize, 1usize];
const FN_421_GLOBALS: &[usize] = &[2usize];
const FN_421_CALLEES: &[usize] = &[0usize, 170usize, 21usize, 163usize, 9usize, 170usize, 120usize, 8usize, 0usize, 173usize, 135usize, 123usize];
const FN_422_GLOBALS: &[usize] = &[2usize];
const FN_422_CALLEES: &[usize] = &[0usize, 170usize, 21usize, 163usize, 9usize, 170usize, 120usize, 8usize];
const FN_423_GLOBALS: &[usize] = &[2usize];
const FN_423_CALLEES: &[usize] = &[0usize, 121usize, 69usize, 13usize, 170usize, 2usize, 119usize, 4usize, 73usize, 173usize];
const FN_424_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_424_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 170usize, 0usize, 166usize, 170usize, 120usize, 0usize, 24usize, 64usize, 0usize, 4usize, 77usize, 13usize, 2usize, 150usize, 20usize, 0usize, 1usize, 0usize, 151usize, 1usize, 13usize, 21usize, 11usize, 173usize];
const FN_425_GLOBALS: &[usize] = &[2usize, 32usize];
const FN_425_CALLEES: &[usize] = &[0usize, 170usize, 114usize, 10usize, 21usize, 163usize, 9usize, 8usize, 0usize, 165usize];
const FN_426_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_426_CALLEES: &[usize] = &[0usize, 64usize];
const FN_427_GLOBALS: &[usize] = &[2usize];
const FN_427_CALLEES: &[usize] = &[0usize, 170usize];
const FN_428_GLOBALS: &[usize] = &[2usize, 32usize, 26usize];
const FN_428_CALLEES: &[usize] = &[0usize, 173usize, 170usize, 77usize, 13usize, 59usize, 2usize];
const FN_429_GLOBALS: &[usize] = &[2usize];
const FN_429_CALLEES: &[usize] = &[0usize, 170usize, 120usize, 0usize, 0usize, 64usize, 170usize];
const FN_430_GLOBALS: &[usize] = &[2usize];
const FN_430_CALLEES: &[usize] = &[0usize, 170usize, 24usize, 170usize, 120usize];
const FN_431_GLOBALS: &[usize] = &[2usize];
const FN_431_CALLEES: &[usize] = &[0usize, 13usize, 2usize, 173usize];
const FN_432_GLOBALS: &[usize] = &[2usize];
const FN_432_CALLEES: &[usize] = &[0usize, 12usize, 170usize, 2usize, 0usize, 24usize, 1usize, 13usize, 4usize, 2usize, 173usize, 11usize];
const FN_433_GLOBALS: &[usize] = &[2usize];
const FN_433_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 64usize, 12usize, 170usize, 120usize, 1usize, 13usize, 4usize, 2usize, 173usize];
const FN_434_GLOBALS: &[usize] = &[2usize];
const FN_434_CALLEES: &[usize] = &[0usize, 133usize, 164usize, 170usize, 1usize, 11usize, 4usize, 6usize];
const FN_435_GLOBALS: &[usize] = &[2usize];
const FN_435_CALLEES: &[usize] = &[0usize, 170usize, 24usize];
fn bound_adapter_436(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_436(vm, p0, p1, p2, p3, p4, host)
}

const FN_437_GLOBALS: &[usize] = &[2usize];
const FN_437_CALLEES: &[usize] = &[0usize, 170usize, 0usize, 64usize, 120usize, 170usize];
const FN_438_GLOBALS: &[usize] = &[2usize];
const FN_438_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 120usize, 0usize, 24usize, 170usize, 1usize, 13usize, 2usize, 13usize, 4usize, 2usize, 173usize];
const FN_439_GLOBALS: &[usize] = &[2usize, 26usize];
const FN_439_CALLEES: &[usize] = &[0usize, 2usize, 170usize, 0usize, 64usize, 21usize, 59usize, 12usize, 152usize, 170usize, 120usize];
fn bound_adapter_440(vm: &mut SubstituteVm, _dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, _g_map: &'static [usize], _c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    SubstituteInstance::fn_440(vm, p0, p1, p2, p3, p4, p5, host)
}

const FN_441_GLOBALS: &[usize] = &[2usize];
const FN_441_CALLEES: &[usize] = &[0usize, 26usize, 170usize, 112usize];
const FN_442_GLOBALS: &[usize] = &[2usize, 28usize, 32usize];
const FN_442_CALLEES: &[usize] = &[0usize, 1usize, 126usize, 170usize, 134usize, 0usize, 173usize, 135usize, 123usize, 133usize, 148usize, 164usize, 122usize, 114usize, 150usize, 170usize, 123usize, 22usize, 10usize, 21usize, 163usize, 9usize, 8usize, 10usize, 23usize];
const FN_443_GLOBALS: &[usize] = &[2usize];
const FN_443_CALLEES: &[usize] = &[0usize, 100usize, 167usize, 98usize];
const FN_444_GLOBALS: &[usize] = &[2usize];
const FN_444_CALLEES: &[usize] = &[0usize, 101usize, 168usize, 102usize, 170usize];
const FN_445_CALLEES: &[usize] = &[170usize];
const FN_466_CALLEES: &[usize] = &[159usize];
const FN_468_CALLEES: &[usize] = &[170usize];
const FN_471_CALLEES: &[usize] = &[170usize];
const FN_475_CALLEES: &[usize] = &[170usize];
const FN_476_CALLEES: &[usize] = &[170usize];
const FN_482_CALLEES: &[usize] = &[170usize];
const FN_485_CALLEES: &[usize] = &[170usize];
const FN_489_CALLEES: &[usize] = &[170usize];
const FN_493_CALLEES: &[usize] = &[170usize];
const FN_494_CALLEES: &[usize] = &[170usize];
const FN_495_CALLEES: &[usize] = &[170usize];
const FN_497_CALLEES: &[usize] = &[170usize];
const FN_498_CALLEES: &[usize] = &[170usize];
const FN_499_CALLEES: &[usize] = &[173usize];
const FN_501_CALLEES: &[usize] = &[172usize];
const FN_502_CALLEES: &[usize] = &[170usize];
const FN_504_CALLEES: &[usize] = &[170usize];
const FN_508_CALLEES: &[usize] = &[170usize];
const FN_511_CALLEES: &[usize] = &[170usize];
const FN_515_CALLEES: &[usize] = &[170usize];
const FN_516_CALLEES: &[usize] = &[170usize];
const FN_517_CALLEES: &[usize] = &[170usize];
const FN_518_GLOBALS: &[usize] = &[2usize];
const FN_518_CALLEES: &[usize] = &[170usize, 13usize, 175usize, 2usize, 173usize];
const FN_519_CALLEES: &[usize] = &[0usize, 170usize, 169usize];
static BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6c39c076049e, globals: FN_338_GLOBALS, callees: FN_338_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_eb4812b996e9, globals: FN_347_GLOBALS, callees: FN_347_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_68a89feca9ac, globals: FN_348_GLOBALS, callees: FN_348_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: bound_adapter_351, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8876b586d518, globals: FN_390_GLOBALS, callees: FN_390_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9b39ffddf5ac, globals: FN_399_GLOBALS, callees: FN_399_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_861f7f9f8293, globals: FN_412_GLOBALS, callees: FN_412_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c37151b9e426, globals: FN_328_GLOBALS, callees: FN_328_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_39304cd17924, globals: FN_330_GLOBALS, callees: FN_330_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5c7fbe91c320, globals: FN_345_GLOBALS, callees: FN_345_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c033230e467d, globals: FN_346_GLOBALS, callees: FN_346_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6323b00ee30d, globals: FN_381_GLOBALS, callees: FN_381_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6a5e0c7f5fd8, globals: FN_383_GLOBALS, callees: FN_383_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_92a16080550d, globals: FN_398_GLOBALS, callees: FN_398_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d34270b34033, globals: FN_405_GLOBALS, callees: FN_405_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1658a63cc13d, globals: FN_411_GLOBALS, callees: FN_411_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_00679aba79f1, globals: FN_414_GLOBALS, callees: FN_414_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_470828509c1f, globals: FN_425_GLOBALS, callees: FN_425_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_cf4421cd1887, globals: FN_363_GLOBALS, callees: FN_363_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_364, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_bd040c2ccb9e, globals: FN_434_GLOBALS, callees: FN_434_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ff45bf778d63, globals: FN_429_GLOBALS, callees: FN_429_CALLEES },
];

static BOUND_SIG_P_I32_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_43b7049b5c3e, globals: FN_204_GLOBALS, callees: FN_204_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3e774f3ed364, globals: FN_315_GLOBALS, callees: FN_315_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b01d37ccbe41, globals: FN_316_GLOBALS, callees: FN_316_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_05192e69479c, globals: FN_320_GLOBALS, callees: FN_320_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a71d0f0b690f, globals: FN_321_GLOBALS, callees: FN_321_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ddba9182ab1e, globals: FN_322_GLOBALS, callees: FN_322_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a71d0f0b690f, globals: FN_323_GLOBALS, callees: FN_323_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8e8ce32781c4, globals: FN_324_GLOBALS, callees: FN_324_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: bound_adapter_325, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_26d029361b79, globals: FN_333_GLOBALS, callees: FN_333_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4af5e5235934, globals: FN_342_GLOBALS, callees: FN_342_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a51a6f130b9d, globals: FN_356_GLOBALS, callees: FN_356_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5980d7baa3c2, globals: FN_358_GLOBALS, callees: FN_358_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4bdeaa40fea3, globals: FN_359_GLOBALS, callees: FN_359_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ab2df1e0b886, globals: FN_360_GLOBALS, callees: FN_360_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_425711e5fabf, globals: FN_368_GLOBALS, callees: FN_368_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c8ab185cd68f, globals: FN_371_GLOBALS, callees: FN_371_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_41b15536cdeb, globals: FN_374_GLOBALS, callees: FN_374_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ab81fb8dea0f, globals: FN_375_GLOBALS, callees: FN_375_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e7c5245daa4d, globals: FN_377_GLOBALS, callees: FN_377_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_11ba055989c4, globals: FN_379_GLOBALS, callees: FN_379_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8297368d09dd, globals: FN_413_GLOBALS, callees: FN_413_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_91625ef6318d, globals: FN_421_GLOBALS, callees: FN_421_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_06cdfe9acadb, globals: FN_422_GLOBALS, callees: FN_422_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4752f4bd5c0c, globals: FN_428_GLOBALS, callees: FN_428_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_73ea4527c9c1, globals: FN_424_GLOBALS, callees: FN_424_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_353, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_i32_ret_i32 { func: bound_adapter_436, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7eefd43dbcb2, globals: FN_427_GLOBALS, callees: FN_427_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i32_ret_i32 { func: crate::ChunkFns::f_63237f5c5e01, globals: FN_438_GLOBALS, callees: FN_438_CALLEES },
];

static BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: crate::ChunkFns::f_a49cf0686297, globals: FN_439_GLOBALS, callees: FN_439_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i32_i32_ret_i32 { func: bound_adapter_440, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_764659bc7eb1, globals: FN_432_GLOBALS, callees: FN_432_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_i64_i64_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_518deb3cdfeb, globals: FN_433_GLOBALS, callees: FN_433_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_2_GLOBALS, callees: FN_2_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_757b65c2657f, globals: FN_3_GLOBALS, callees: FN_3_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c306a53e8e53, globals: FN_5_GLOBALS, callees: FN_5_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_59e76117581e, globals: FN_6_GLOBALS, callees: FN_6_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8d6b3b92f5ed, globals: FN_7_GLOBALS, callees: FN_7_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_dfdfd22fc37f, globals: FN_8_GLOBALS, callees: FN_8_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a000f2ed484b, globals: FN_9_GLOBALS, callees: FN_9_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9be3c5a17018, globals: FN_10_GLOBALS, callees: FN_10_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_13_GLOBALS, callees: FN_13_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_423f6a4ba119, globals: FN_14_GLOBALS, callees: FN_14_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_111bac18dcc7, globals: FN_18_GLOBALS, callees: FN_18_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b5f7c431eb53, globals: FN_19_GLOBALS, callees: FN_19_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_06d6efe54132, globals: FN_20_GLOBALS, callees: FN_20_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a63c8aec8bea, globals: FN_21_GLOBALS, callees: FN_21_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_22_GLOBALS, callees: FN_22_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_23_GLOBALS, callees: FN_23_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_111bac18dcc7, globals: FN_25_GLOBALS, callees: FN_25_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_27_GLOBALS, callees: FN_27_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a0471429647e, globals: FN_28_GLOBALS, callees: FN_28_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a0471429647e, globals: FN_29_GLOBALS, callees: FN_29_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_30_GLOBALS, callees: FN_30_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_31_GLOBALS, callees: FN_31_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_32_GLOBALS, callees: FN_32_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_33_GLOBALS, callees: FN_33_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e449b7d69305, globals: FN_34_GLOBALS, callees: FN_34_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_803b74d4bfe4, globals: FN_35_GLOBALS, callees: FN_35_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c1c196c39ac6, globals: FN_38_GLOBALS, callees: FN_38_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_24c35fc6d464, globals: FN_39_GLOBALS, callees: FN_39_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_94db3d8eb099, globals: FN_40_GLOBALS, callees: FN_40_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_94db3d8eb099, globals: FN_41_GLOBALS, callees: FN_41_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_24c35fc6d464, globals: FN_42_GLOBALS, callees: FN_42_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_25aa02c6e82e, globals: FN_48_GLOBALS, callees: FN_48_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_36cdc92cd82b, globals: FN_51_GLOBALS, callees: FN_51_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b110e2a563e0, globals: FN_52_GLOBALS, callees: FN_52_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_df602fe89b9c, globals: FN_53_GLOBALS, callees: FN_53_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3906ffb682e2, globals: FN_54_GLOBALS, callees: FN_54_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_7f76e2ec47f4, globals: FN_55_GLOBALS, callees: FN_55_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c15d1c3ebfe3, globals: FN_57_GLOBALS, callees: FN_57_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_59_GLOBALS, callees: FN_59_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_757b65c2657f, globals: FN_60_GLOBALS, callees: FN_60_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c306a53e8e53, globals: FN_62_GLOBALS, callees: FN_62_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_59e76117581e, globals: FN_63_GLOBALS, callees: FN_63_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f4c8ec638ca4, globals: FN_64_GLOBALS, callees: FN_64_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_149d577c8585, globals: FN_65_GLOBALS, callees: FN_65_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5072c60db662, globals: FN_66_GLOBALS, callees: FN_66_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_057484a12048, globals: FN_68_GLOBALS, callees: FN_68_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_71_GLOBALS, callees: FN_71_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_423f6a4ba119, globals: FN_72_GLOBALS, callees: FN_72_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_111bac18dcc7, globals: FN_79_GLOBALS, callees: FN_79_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b5f7c431eb53, globals: FN_80_GLOBALS, callees: FN_80_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_06d6efe54132, globals: FN_83_GLOBALS, callees: FN_83_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_90e858e7ef85, globals: FN_84_GLOBALS, callees: FN_84_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_85_GLOBALS, callees: FN_85_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_86_GLOBALS, callees: FN_86_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_111bac18dcc7, globals: FN_87_GLOBALS, callees: FN_87_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_594a92815f60, globals: FN_90_GLOBALS, callees: FN_90_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_91_GLOBALS, callees: FN_91_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_92_GLOBALS, callees: FN_92_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_93_GLOBALS, callees: FN_93_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_95_GLOBALS, callees: FN_95_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_24c35fc6d464, globals: FN_96_GLOBALS, callees: FN_96_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_61dbe0011249, globals: FN_97_GLOBALS, callees: FN_97_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1afabc2fa302, globals: FN_99_GLOBALS, callees: FN_99_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_24c35fc6d464, globals: FN_100_GLOBALS, callees: FN_100_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_99f3bede8eaa, globals: FN_102_GLOBALS, callees: FN_102_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_0ee6c6b1dc12, globals: FN_103_GLOBALS, callees: FN_103_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_24c35fc6d464, globals: FN_104_GLOBALS, callees: FN_104_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_748cabfacefa, globals: FN_111_GLOBALS, callees: FN_111_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_677ada2d0b61, globals: FN_112_GLOBALS, callees: FN_112_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_677ada2d0b61, globals: FN_113_GLOBALS, callees: FN_113_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_677ada2d0b61, globals: FN_115_GLOBALS, callees: FN_115_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fdf3bbe14b92, globals: FN_117_GLOBALS, callees: FN_117_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_47f8b0abb248, globals: FN_118_GLOBALS, callees: FN_118_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a97dc062c945, globals: FN_119_GLOBALS, callees: FN_119_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_47f8b0abb248, globals: FN_120_GLOBALS, callees: FN_120_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_47f8b0abb248, globals: FN_122_GLOBALS, callees: FN_122_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_734824036ea3, globals: FN_123_GLOBALS, callees: FN_123_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_124_GLOBALS, callees: FN_124_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_423f6a4ba119, globals: FN_125_GLOBALS, callees: FN_125_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_31f6979e5c33, globals: FN_133_GLOBALS, callees: FN_133_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b69cfde3a468, globals: FN_134_GLOBALS, callees: FN_134_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_04554787e375, globals: FN_135_GLOBALS, callees: FN_135_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_50b78823260c, globals: FN_136_GLOBALS, callees: FN_136_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_10e7f8845173, globals: FN_138_GLOBALS, callees: FN_138_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_125de85fcb68, globals: FN_139_GLOBALS, callees: FN_139_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_236bee680c54, globals: FN_140_GLOBALS, callees: FN_140_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_141_GLOBALS, callees: FN_141_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fbec233764ca, globals: FN_142_GLOBALS, callees: FN_142_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_111bac18dcc7, globals: FN_143_GLOBALS, callees: FN_143_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_145_GLOBALS, callees: FN_145_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_af8c4880c802, globals: FN_146_GLOBALS, callees: FN_146_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5e8db5c7a9b7, globals: FN_147_GLOBALS, callees: FN_147_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_19fb7e40e4fb, globals: FN_148_GLOBALS, callees: FN_148_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f214b63b3a61, globals: FN_149_GLOBALS, callees: FN_149_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_00569236864b, globals: FN_157_GLOBALS, callees: FN_157_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_49bdd9e39fc2, globals: FN_160_GLOBALS, callees: FN_160_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_169e59dde1f4, globals: FN_161_GLOBALS, callees: FN_161_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_dde458c8df34, globals: FN_162_GLOBALS, callees: FN_162_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fd5a7246df5c, globals: FN_163_GLOBALS, callees: FN_163_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2bc78862157f, globals: FN_164_GLOBALS, callees: FN_164_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b6e5177c73c, globals: FN_165_GLOBALS, callees: FN_165_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f30e3c8e921c, globals: FN_170_GLOBALS, callees: FN_170_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_90b615be7074, globals: FN_171_GLOBALS, callees: FN_171_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e4ff34266085, globals: FN_172_GLOBALS, callees: FN_172_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6e9ed06f1346, globals: FN_201_GLOBALS, callees: FN_201_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c0e731f33281, globals: FN_203_GLOBALS, callees: FN_203_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_9893a1bb0627, globals: FN_210_GLOBALS, callees: FN_210_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b787d95b1a1d, globals: FN_211_GLOBALS, callees: FN_211_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0a58c633a028, globals: FN_217_GLOBALS, callees: FN_217_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9be3c5a17018, globals: FN_218_GLOBALS, callees: FN_218_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_78c63655011e, globals: FN_257_GLOBALS, callees: FN_257_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_78c63655011e, globals: FN_258_GLOBALS, callees: FN_258_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_9f7284c6687d, globals: FN_261_GLOBALS, callees: FN_261_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b8957e061751, globals: FN_270_GLOBALS, callees: FN_270_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b8957e061751, globals: FN_271_GLOBALS, callees: FN_271_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b8957e061751, globals: FN_272_GLOBALS, callees: FN_272_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3a7cdf101d15, globals: FN_274_GLOBALS, callees: FN_274_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_326456246bf0, globals: FN_275_GLOBALS, callees: FN_275_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d25d095d18a1, globals: FN_277_GLOBALS, callees: FN_277_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_775f33b21c66, globals: FN_311_GLOBALS, callees: FN_311_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0adee4ae23ad, globals: FN_312_GLOBALS, callees: FN_312_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2570bcecc0ea, globals: FN_313_GLOBALS, callees: FN_313_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_52264fed7f98, globals: FN_314_GLOBALS, callees: FN_314_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_092d5e9313ae, globals: FN_326_GLOBALS, callees: FN_326_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f041124f61b1, globals: FN_327_GLOBALS, callees: FN_327_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7f1669d3cb74, globals: FN_329_GLOBALS, callees: FN_329_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4130cb2b4333, globals: FN_332_GLOBALS, callees: FN_332_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ea175658a3f6, globals: FN_334_GLOBALS, callees: FN_334_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_34b65ea3c625, globals: FN_335_GLOBALS, callees: FN_335_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a3db20453710, globals: FN_336_GLOBALS, callees: FN_336_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_93a861c4a576, globals: FN_337_GLOBALS, callees: FN_337_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3132dbbca2e4, globals: FN_340_GLOBALS, callees: FN_340_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_752d70a53493, globals: FN_341_GLOBALS, callees: FN_341_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3a612166fbc1, globals: FN_343_GLOBALS, callees: FN_343_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_6238e245d66b, globals: FN_344_GLOBALS, callees: FN_344_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9887121d5f5b, globals: FN_354_GLOBALS, callees: FN_354_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_169459194901, globals: FN_355_GLOBALS, callees: FN_355_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_304f4e2e5894, globals: FN_372_GLOBALS, callees: FN_372_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b3300eccd2e3, globals: FN_385_GLOBALS, callees: FN_385_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_930fb951f451, globals: FN_387_GLOBALS, callees: FN_387_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2bf82a40bfd1, globals: FN_388_GLOBALS, callees: FN_388_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_142615239693, globals: FN_389_GLOBALS, callees: FN_389_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a2d5495e087b, globals: FN_397_GLOBALS, callees: FN_397_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_15d86426f895, globals: FN_401_GLOBALS, callees: FN_401_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f8db50892efd, globals: FN_402_GLOBALS, callees: FN_402_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_db0bc22ed2bc, globals: FN_403_GLOBALS, callees: FN_403_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5d1afd8e0f94, globals: FN_416_GLOBALS, callees: FN_416_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_10d44ace3240, globals: FN_417_GLOBALS, callees: FN_417_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3aa310173314, globals: FN_418_GLOBALS, callees: FN_418_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e42ee813bc70, globals: FN_420_GLOBALS, callees: FN_420_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e9ca23940552, globals: FN_430_GLOBALS, callees: FN_430_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7e6e155cd07f, globals: FN_435_GLOBALS, callees: FN_435_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: crate::ChunkFns::f_c59b3a721df2, globals: FN_441_GLOBALS, callees: FN_441_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_c6e97ee70046, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5015758bb709, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3948a84700b8, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_162b60a1a7e7, globals: &[], callees: FN_466_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_11c79f5620b0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ea4faf22326d, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a43a5ae7b21f, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_140fb33a5afe, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_32917fc773d9, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_fa57b0c2b6ab, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_2c680f88091b, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_7d1f4d7fcad4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a74c85b451e0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3f75c31e0aa0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_aba70ab0b976, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ffb3b9e53e54, globals: &[], callees: FN_495_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_deffe42432b7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_499_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_88792_2::ChunkFns::f_03e481579af4, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f96a9e02e90e, globals: &[], callees: FN_501_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ec7fee50bb79, globals: &[], callees: FN_504_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_5591fa286389, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i32 { func: crate::ChunkFns::f_8db1ea869356, globals: FN_518_GLOBALS, callees: FN_518_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_044a8ec592b3, globals: FN_56_GLOBALS, callees: FN_56_CALLEES },
];

static BOUND_SIG_P_I32_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_363e83a8dfd0, globals: FN_207_GLOBALS, callees: FN_207_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_471_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_71d8a2d6235d, globals: &[], callees: FN_485_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e79c4e116bfd, globals: &[], callees: FN_489_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_bc6c808270d1, globals: &[], callees: FN_493_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i32_ret_void { func: ctb_wasm_sub_85899_88792::ChunkFns::f_8fa562cbc853, globals: &[], callees: FN_497_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_049f42f82441, globals: FN_367_GLOBALS, callees: FN_367_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e4c35ffedf91, globals: FN_378_GLOBALS, callees: FN_378_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8520168e6fb0, globals: FN_303_GLOBALS, callees: FN_303_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_45f57d0e5533, globals: FN_260_GLOBALS, callees: FN_260_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e27c5554a5f9, globals: FN_276_GLOBALS, callees: FN_276_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a8bdc8a042ab, globals: FN_366_GLOBALS, callees: FN_366_CALLEES },
];

static BOUND_SIG_P_I32_I64_I32_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_0a0fecb79fc7, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i32_ret_void { func: ctb_wasm_sub_85899_84192::ChunkFns::f_a46dcb1ea662, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9a179e670509, globals: FN_361_GLOBALS, callees: FN_361_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1bec965f15ec, globals: FN_362_GLOBALS, callees: FN_362_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f252cdb6d880, globals: FN_213_GLOBALS, callees: FN_213_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3415c1046714, globals: FN_225_GLOBALS, callees: FN_225_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_11c68ae049da, globals: FN_226_GLOBALS, callees: FN_226_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_0612ef3ffd44, globals: FN_349_GLOBALS, callees: FN_349_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7cb76b43d7aa, globals: FN_350_GLOBALS, callees: FN_350_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a9911fc93886, globals: FN_394_GLOBALS, callees: FN_394_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1d59b81a0dfd, globals: FN_395_GLOBALS, callees: FN_395_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c5de17e582be, globals: FN_396_GLOBALS, callees: FN_396_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_aaab50b0bde0, globals: FN_408_GLOBALS, callees: FN_408_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_475_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_88792::ChunkFns::f_9607d677c9db, globals: &[], callees: FN_494_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_9adecba56606, globals: &[], callees: FN_498_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3785e118bd09, globals: FN_208_GLOBALS, callees: FN_208_CALLEES },
];

static BOUND_SIG_P_I32_I64_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3b6f3fbbb4a3, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_371451ca8a73, globals: FN_185_GLOBALS, callees: FN_185_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0eac6dccc82b, globals: FN_191_GLOBALS, callees: FN_191_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_53b3fdc203bd, globals: FN_192_GLOBALS, callees: FN_192_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1311126ba2b1, globals: FN_193_GLOBALS, callees: FN_193_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_2c93fc822804, globals: FN_194_GLOBALS, callees: FN_194_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ffd4da985b39, globals: FN_195_GLOBALS, callees: FN_195_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_74a8efcad315, globals: FN_205_GLOBALS, callees: FN_205_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c72082493be8, globals: FN_212_GLOBALS, callees: FN_212_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b26a1276fa14, globals: FN_223_GLOBALS, callees: FN_223_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5075a467a0a4, globals: FN_255_GLOBALS, callees: FN_255_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c77367870f1d, globals: FN_256_GLOBALS, callees: FN_256_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7465d459ce45, globals: FN_298_GLOBALS, callees: FN_298_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1cb78de847ee, globals: FN_300_GLOBALS, callees: FN_300_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dfb61fc942e3, globals: FN_301_GLOBALS, callees: FN_301_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_8a540fa5ccb8, globals: FN_357_GLOBALS, callees: FN_357_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_d336df97d7e4, globals: FN_369_GLOBALS, callees: FN_369_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_156bbd10bc80, globals: FN_391_GLOBALS, callees: FN_391_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_45d0e9f9932a, globals: FN_393_GLOBALS, callees: FN_393_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_67a5354b13ac, globals: FN_407_GLOBALS, callees: FN_407_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_5626e4a846b3, globals: FN_410_GLOBALS, callees: FN_410_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a65cbc90b081, globals: FN_431_GLOBALS, callees: FN_431_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: crate::ChunkFns::f_14a85231e8f4, globals: FN_437_GLOBALS, callees: FN_437_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_476_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a4027a2778a0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_b72dd4508945, globals: &[], callees: FN_508_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_87279bd968a2, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_e849c87b3008, globals: &[], callees: FN_517_CALLEES },
];

static BOUND_SIG_P_I32_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7adc4ccad0b7, globals: FN_196_GLOBALS, callees: FN_196_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_2663525a2907, globals: FN_197_GLOBALS, callees: FN_197_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_87ba57590040, globals: FN_302_GLOBALS, callees: FN_302_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_f2a5deac5834, globals: FN_406_GLOBALS, callees: FN_406_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_853e96823915, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I32_I64_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_i64_ret_void { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_90383cde56ba, globals: &[], callees: FN_516_CALLEES },
];

static BOUND_SIG_P_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b11fa66f7060, globals: FN_0_GLOBALS, callees: FN_0_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f32708b0e735, globals: FN_4_GLOBALS, callees: FN_4_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_bcbf68ec2da2, globals: FN_11_GLOBALS, callees: FN_11_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3fe99bc7e03a, globals: FN_12_GLOBALS, callees: FN_12_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a0aa93a49f7f, globals: FN_16_GLOBALS, callees: FN_16_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c22c58526d2, globals: FN_17_GLOBALS, callees: FN_17_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2f2cd3b0e202, globals: FN_26_GLOBALS, callees: FN_26_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f353263f4cda, globals: FN_36_GLOBALS, callees: FN_36_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6b3eb0492970, globals: FN_43_GLOBALS, callees: FN_43_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_441b59d8659c, globals: FN_44_GLOBALS, callees: FN_44_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_401ac12a07ff, globals: FN_45_GLOBALS, callees: FN_45_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d4f1fd51e549, globals: FN_46_GLOBALS, callees: FN_46_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_7c571b6c0fb1, globals: FN_47_GLOBALS, callees: FN_47_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_726f1f345e51, globals: FN_58_GLOBALS, callees: FN_58_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f32708b0e735, globals: FN_61_GLOBALS, callees: FN_61_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fbc0cdc7a6b2, globals: FN_67_GLOBALS, callees: FN_67_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6d20b278db94, globals: FN_69_GLOBALS, callees: FN_69_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6d20b278db94, globals: FN_70_GLOBALS, callees: FN_70_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a3b6541ed4e6, globals: FN_74_GLOBALS, callees: FN_74_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a0aa93a49f7f, globals: FN_76_GLOBALS, callees: FN_76_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_8c22c58526d2, globals: FN_77_GLOBALS, callees: FN_77_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5cd3a4a1af6d, globals: FN_78_GLOBALS, callees: FN_78_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_9a5ae54f3827, globals: FN_82_GLOBALS, callees: FN_82_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_bd960f274245, globals: FN_88_GLOBALS, callees: FN_88_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6d20b278db94, globals: FN_89_GLOBALS, callees: FN_89_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_eba21c7cfd33, globals: FN_94_GLOBALS, callees: FN_94_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_219349ead286, globals: FN_98_GLOBALS, callees: FN_98_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d5a61cd759e1, globals: FN_101_GLOBALS, callees: FN_101_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_73ee12ff8555, globals: FN_105_GLOBALS, callees: FN_105_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3038b8330883, globals: FN_106_GLOBALS, callees: FN_106_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_c3c7d49d7993, globals: FN_107_GLOBALS, callees: FN_107_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_401ac12a07ff, globals: FN_108_GLOBALS, callees: FN_108_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_d4f1fd51e549, globals: FN_109_GLOBALS, callees: FN_109_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_7c571b6c0fb1, globals: FN_110_GLOBALS, callees: FN_110_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3f78dd825796, globals: FN_114_GLOBALS, callees: FN_114_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5fd6ba1bcf9a, globals: FN_116_GLOBALS, callees: FN_116_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3cc261890444, globals: FN_121_GLOBALS, callees: FN_121_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_368a9119a47a, globals: FN_127_GLOBALS, callees: FN_127_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ebf0e842459a, globals: FN_128_GLOBALS, callees: FN_128_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e3396083acbb, globals: FN_129_GLOBALS, callees: FN_129_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b384d46ef2ff, globals: FN_130_GLOBALS, callees: FN_130_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a3b6541ed4e6, globals: FN_132_GLOBALS, callees: FN_132_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_18de65fff891, globals: FN_137_GLOBALS, callees: FN_137_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4e813f48e76e, globals: FN_144_GLOBALS, callees: FN_144_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_cd5cf7cf9ee9, globals: FN_150_GLOBALS, callees: FN_150_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_905e32507202, globals: FN_151_GLOBALS, callees: FN_151_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b19fc4701fe5, globals: FN_152_GLOBALS, callees: FN_152_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_7092311c6bd9, globals: FN_153_GLOBALS, callees: FN_153_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_905e32507202, globals: FN_154_GLOBALS, callees: FN_154_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b19fc4701fe5, globals: FN_155_GLOBALS, callees: FN_155_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_db917305d06d, globals: FN_156_GLOBALS, callees: FN_156_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_3bb7ef52507a, globals: FN_158_GLOBALS, callees: FN_158_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_94304ed4fd8a, globals: FN_159_GLOBALS, callees: FN_159_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_bb56cba58af5, globals: FN_166_GLOBALS, callees: FN_166_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_0e6cdc8eb41a, globals: FN_167_GLOBALS, callees: FN_167_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_1a47511cc6ce, globals: FN_168_GLOBALS, callees: FN_168_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6c707973bead, globals: FN_169_GLOBALS, callees: FN_169_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a591fc1fb7ad, globals: FN_173_GLOBALS, callees: FN_173_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_16f176dabba4, globals: FN_174_GLOBALS, callees: FN_174_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f009a9dde54e, globals: FN_175_GLOBALS, callees: FN_175_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_5cd3a4a1af6d, globals: FN_176_GLOBALS, callees: FN_176_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_959338199f02, globals: FN_177_GLOBALS, callees: FN_177_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1c9ab530b7b0, globals: FN_178_GLOBALS, callees: FN_178_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_095faf36117b, globals: FN_180_GLOBALS, callees: FN_180_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_67f1b518f3de, globals: FN_181_GLOBALS, callees: FN_181_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_eba21c7cfd33, globals: FN_182_GLOBALS, callees: FN_182_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_a0aa93a49f7f, globals: FN_183_GLOBALS, callees: FN_183_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e6de5bc790a7, globals: FN_184_GLOBALS, callees: FN_184_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d7ef0843fd18, globals: FN_186_GLOBALS, callees: FN_186_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d2edcef27d6f, globals: FN_187_GLOBALS, callees: FN_187_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1584c609c106, globals: FN_188_GLOBALS, callees: FN_188_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a11a34ded5c9, globals: FN_189_GLOBALS, callees: FN_189_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_04ae7da771bb, globals: FN_198_GLOBALS, callees: FN_198_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d64a62e62082, globals: FN_199_GLOBALS, callees: FN_199_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_24bab7d90daf, globals: FN_202_GLOBALS, callees: FN_202_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_617873c94c28, globals: FN_206_GLOBALS, callees: FN_206_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6cd6f572509d, globals: FN_209_GLOBALS, callees: FN_209_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6cd6f572509d, globals: FN_214_GLOBALS, callees: FN_214_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fd7a65c8397a, globals: FN_216_GLOBALS, callees: FN_216_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e52379c51846, globals: FN_219_GLOBALS, callees: FN_219_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b292776cb3c6, globals: FN_220_GLOBALS, callees: FN_220_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_cd75cebde678, globals: FN_221_GLOBALS, callees: FN_221_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_60ab44a09dcc, globals: FN_222_GLOBALS, callees: FN_222_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f1cb8ab452e7, globals: FN_224_GLOBALS, callees: FN_224_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ce612092e7b5, globals: FN_227_GLOBALS, callees: FN_227_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_97d25677a0d6, globals: FN_228_GLOBALS, callees: FN_228_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_97d25677a0d6, globals: FN_229_GLOBALS, callees: FN_229_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a7f7d69da19d, globals: FN_230_GLOBALS, callees: FN_230_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_9c3b71e4eeb1, globals: FN_231_GLOBALS, callees: FN_231_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4910848e9e19, globals: FN_232_GLOBALS, callees: FN_232_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_d6e9f47b00cb, globals: FN_233_GLOBALS, callees: FN_233_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_84dca635ec2f, globals: FN_234_GLOBALS, callees: FN_234_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_03600f77530f, globals: FN_235_GLOBALS, callees: FN_235_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_e5132e6b7c60, globals: FN_236_GLOBALS, callees: FN_236_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_52c26ab2d183, globals: FN_237_GLOBALS, callees: FN_237_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_827524d0a248, globals: FN_238_GLOBALS, callees: FN_238_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_108aa1c6912f, globals: FN_239_GLOBALS, callees: FN_239_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c0300b1101da, globals: FN_240_GLOBALS, callees: FN_240_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fd7a65c8397a, globals: FN_241_GLOBALS, callees: FN_241_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_9262b4a00d6d, globals: FN_242_GLOBALS, callees: FN_242_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fd7a65c8397a, globals: FN_243_GLOBALS, callees: FN_243_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_8c6b0e8fb03c, globals: FN_244_GLOBALS, callees: FN_244_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6cd6f572509d, globals: FN_245_GLOBALS, callees: FN_245_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99237119db1f, globals: FN_246_GLOBALS, callees: FN_246_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6d20b278db94, globals: FN_247_GLOBALS, callees: FN_247_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_6f45e62856b6, globals: FN_248_GLOBALS, callees: FN_248_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_6d20b278db94, globals: FN_249_GLOBALS, callees: FN_249_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4f32bd4bd916, globals: FN_250_GLOBALS, callees: FN_250_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ece87f740dd9, globals: FN_251_GLOBALS, callees: FN_251_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ded45ea35c06, globals: FN_252_GLOBALS, callees: FN_252_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ad547a96223d, globals: FN_253_GLOBALS, callees: FN_253_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_84b95142a977, globals: FN_254_GLOBALS, callees: FN_254_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_fde65d8cf8cd, globals: FN_259_GLOBALS, callees: FN_259_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_847489c9aaba, globals: FN_263_GLOBALS, callees: FN_263_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_18463650ca83, globals: FN_264_GLOBALS, callees: FN_264_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_ca35fe2f327f, globals: FN_265_GLOBALS, callees: FN_265_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_edeade2f63e4, globals: FN_267_GLOBALS, callees: FN_267_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4f0d15abb31e, globals: FN_268_GLOBALS, callees: FN_268_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_585391c642f6, globals: FN_269_GLOBALS, callees: FN_269_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_99da3c7416f8, globals: FN_278_GLOBALS, callees: FN_278_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_650b8de7252a, globals: FN_279_GLOBALS, callees: FN_279_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_126be09f7614, globals: FN_280_GLOBALS, callees: FN_280_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91de3269a8ff, globals: FN_281_GLOBALS, callees: FN_281_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_3c2cc72be136, globals: FN_282_GLOBALS, callees: FN_282_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_488ffee9da18, globals: FN_283_GLOBALS, callees: FN_283_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dbb3776b683b, globals: FN_284_GLOBALS, callees: FN_284_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_dbb3776b683b, globals: FN_285_GLOBALS, callees: FN_285_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_db7d4ed33fd3, globals: FN_286_GLOBALS, callees: FN_286_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_f046f4f65d39, globals: FN_287_GLOBALS, callees: FN_287_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_7c423c0d4d27, globals: FN_288_GLOBALS, callees: FN_288_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0b32fee4c45e, globals: FN_289_GLOBALS, callees: FN_289_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1863cb2253c, globals: FN_290_GLOBALS, callees: FN_290_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_97d105e93961, globals: FN_291_GLOBALS, callees: FN_291_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_be3b0ba62d2e, globals: FN_292_GLOBALS, callees: FN_292_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_bbd86af90f60, globals: FN_293_GLOBALS, callees: FN_293_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_63bb00fcaa5b, globals: FN_294_GLOBALS, callees: FN_294_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c329713b9cb4, globals: FN_295_GLOBALS, callees: FN_295_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_0b32fee4c45e, globals: FN_296_GLOBALS, callees: FN_296_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_011825e7331c, globals: FN_297_GLOBALS, callees: FN_297_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_89aeac074ef5, globals: FN_299_GLOBALS, callees: FN_299_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1bbb1b10f224, globals: FN_304_GLOBALS, callees: FN_304_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b80823ffdb60, globals: FN_305_GLOBALS, callees: FN_305_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b18535cae21b, globals: FN_306_GLOBALS, callees: FN_306_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_198b210a8431, globals: FN_307_GLOBALS, callees: FN_307_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_c1d498263a3e, globals: FN_308_GLOBALS, callees: FN_308_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_b1aa496ebedb, globals: FN_309_GLOBALS, callees: FN_309_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5acf70a239ab, globals: FN_310_GLOBALS, callees: FN_310_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_c256cb372077, globals: FN_317_GLOBALS, callees: FN_317_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_33c9ff5ac634, globals: FN_318_GLOBALS, callees: FN_318_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_1127110154e9, globals: FN_331_GLOBALS, callees: FN_331_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_e367e699c118, globals: FN_339_GLOBALS, callees: FN_339_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_9ca361dded90, globals: FN_352_GLOBALS, callees: FN_352_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_2bcf2c40cac8, globals: FN_365_GLOBALS, callees: FN_365_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_3b0357dd188c, globals: FN_370_GLOBALS, callees: FN_370_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_dff485e659f5, globals: FN_373_GLOBALS, callees: FN_373_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a7fec0e43c1c, globals: FN_376_GLOBALS, callees: FN_376_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_68d36dcbb9eb, globals: FN_380_GLOBALS, callees: FN_380_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_eea7d59d7f77, globals: FN_382_GLOBALS, callees: FN_382_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_7fb545ed4d41, globals: FN_386_GLOBALS, callees: FN_386_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_eb14e4834909, globals: FN_392_GLOBALS, callees: FN_392_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_30d24b97b605, globals: FN_400_GLOBALS, callees: FN_400_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ed81d78041e7, globals: FN_404_GLOBALS, callees: FN_404_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_4529305281b7, globals: FN_409_GLOBALS, callees: FN_409_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_ced7fbe7ff5c, globals: FN_415_GLOBALS, callees: FN_415_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_b64066dab0d0, globals: FN_419_GLOBALS, callees: FN_419_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_29f9a5ebade5, globals: FN_423_GLOBALS, callees: FN_423_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_a05b79a08d5a, globals: FN_426_GLOBALS, callees: FN_426_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: crate::ChunkFns::f_74541fd36256, globals: FN_442_GLOBALS, callees: FN_442_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: crate::ChunkFns::f_dbd119a51843, globals: FN_443_GLOBALS, callees: FN_443_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: crate::ChunkFns::f_95c485eed4f7, globals: FN_444_GLOBALS, callees: FN_444_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_5e1271fe89af, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3dd4bf2481ba, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c47bb8df9be0, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_cbe0184bd9b5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_1a71d29336df, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_1::ChunkFns::f_8b3529200404, globals: &[], callees: FN_502_CALLEES },
];

static BOUND_SIG_P_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_f3060cd0e126, globals: FN_49_GLOBALS, callees: FN_49_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_a40656734afd, globals: FN_190_GLOBALS, callees: FN_190_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_4c706174ae85, globals: FN_215_GLOBALS, callees: FN_215_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_91edf048cd72, globals: FN_266_GLOBALS, callees: FN_266_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_1e463174ed6e, globals: FN_273_GLOBALS, callees: FN_273_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_c239f066ccbc, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I32_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_79815729aec3, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_16e5e69025c5, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i32_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_53b864d8a1de, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_I64_I32_I32_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_i32_i32_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_05dd7b377541, globals: FN_384_GLOBALS, callees: FN_384_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_ac05b92d8612, globals: FN_24_GLOBALS, callees: FN_24_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e8cfac12b6a6, globals: FN_50_GLOBALS, callees: FN_50_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e8cfac12b6a6, globals: FN_81_GLOBALS, callees: FN_81_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_e8cfac12b6a6, globals: FN_179_GLOBALS, callees: FN_179_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_ce7a44b7f744, globals: &[], callees: FN_511_CALLEES },
];

static BOUND_SIG_P_I64_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_2b59315b7818, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_0de929be56dc, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a5a79dab7242, globals: &[], callees: &[] },
];

static BOUND_SIG_P_I64_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fc5665d33dbd, globals: FN_15_GLOBALS, callees: FN_15_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_2e0719a4eefa, globals: FN_37_GLOBALS, callees: FN_37_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_b0fae820c0fc, globals: FN_73_GLOBALS, callees: FN_73_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_fc5665d33dbd, globals: FN_75_GLOBALS, callees: FN_75_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_4f051003acf7, globals: FN_126_GLOBALS, callees: FN_126_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_85db74bf92ce, globals: FN_131_GLOBALS, callees: FN_131_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_19ba56f7e937, globals: FN_200_GLOBALS, callees: FN_200_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_1::ChunkFns::f_ee190614c423, globals: &[], callees: FN_445_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_15ed6333638e, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a95199099e27, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_609444ff4048, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_f36d2b83b7ff, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_468_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_3961cde2a530, globals: &[], callees: FN_482_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6e1bc397641, globals: &[], callees: FN_515_CALLEES },
];

static BOUND_SIG_P_I64_RET_I64: &[ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
    ctb_wasm_substitutes_dispatch::Bound_p_i64_ret_i64 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_554f71c39a7a, globals: &[], callees: &[] },
];

static BOUND_SIG_P_UNIT_RET_I32: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_5::ChunkFns::f_5859026e4652, globals: FN_262_GLOBALS, callees: FN_262_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_99792_6::ChunkFns::f_45030f24f00c, globals: FN_319_GLOBALS, callees: FN_319_CALLEES },
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_i32 { func: ctb_wasm_sub_85899_83092_2::ChunkFns::f_a6a8842e4b04, globals: &[], callees: FN_519_CALLEES },
];

static BOUND_SIG_P_UNIT_RET_VOID: &[ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void] = &[
    ctb_wasm_substitutes_dispatch::Bound_p_unit_ret_void { func: ctb_wasm_sub_85899_99792_4::ChunkFns::f_90deee2279e7, globals: FN_1_GLOBALS, callees: FN_1_CALLEES },
];

static DISPATCH: ctb_wasm_substitutes_dispatch::ModuleDispatch = ctb_wasm_substitutes_dispatch::ModuleDispatch {
    sig_p_i32_i32_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i32_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_I64_I64_I32_RET_I32,
    sig_p_i32_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I32_I32_RET_I32,
    sig_p_i32_i32_i64_i64_i64_i32_ret_i32: BOUND_SIG_P_I32_I32_I64_I64_I64_I32_RET_I32,
    sig_p_i32_i32_ret_i32: BOUND_SIG_P_I32_I32_RET_I32,
    sig_p_i32_i32_ret_i64: BOUND_SIG_P_I32_I32_RET_I64,
    sig_p_i32_i32_ret_void: BOUND_SIG_P_I32_I32_RET_VOID,
    sig_p_i32_i64_i32_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_I32_RET_I32,
    sig_p_i32_i64_i32_i32_ret_i64: BOUND_SIG_P_I32_I64_I32_I32_RET_I64,
    sig_p_i32_i64_i32_ret_i32: BOUND_SIG_P_I32_I64_I32_RET_I32,
    sig_p_i32_i64_i32_ret_void: BOUND_SIG_P_I32_I64_I32_RET_VOID,
    sig_p_i32_i64_i64_i32_ret_i64: BOUND_SIG_P_I32_I64_I64_I32_RET_I64,
    sig_p_i32_i64_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_i32: BOUND_SIG_P_I32_I64_I64_RET_I32,
    sig_p_i32_i64_i64_ret_i64: BOUND_SIG_P_I32_I64_I64_RET_I64,
    sig_p_i32_i64_i64_ret_void: BOUND_SIG_P_I32_I64_I64_RET_VOID,
    sig_p_i32_i64_ret_i32: BOUND_SIG_P_I32_I64_RET_I32,
    sig_p_i32_i64_ret_i64: BOUND_SIG_P_I32_I64_RET_I64,
    sig_p_i32_i64_ret_void: BOUND_SIG_P_I32_I64_RET_VOID,
    sig_p_i32_ret_i32: BOUND_SIG_P_I32_RET_I32,
    sig_p_i32_ret_i64: BOUND_SIG_P_I32_RET_I64,
    sig_p_i64_i32_ret_i64: BOUND_SIG_P_I64_I32_RET_I64,
    sig_p_i64_i64_i32_i32_ret_i32: BOUND_SIG_P_I64_I64_I32_I32_RET_I32,
    sig_p_i64_i64_ret_i32: BOUND_SIG_P_I64_I64_RET_I32,
    sig_p_i64_i64_ret_i64: BOUND_SIG_P_I64_I64_RET_I64,
    sig_p_i64_ret_i32: BOUND_SIG_P_I64_RET_I32,
    sig_p_i64_ret_i64: BOUND_SIG_P_I64_RET_I64,
    sig_p_unit_ret_i32: BOUND_SIG_P_UNIT_RET_I32,
    sig_p_unit_ret_void: BOUND_SIG_P_UNIT_RET_VOID,
    ..ctb_wasm_substitutes_dispatch::ModuleDispatch::EMPTY
};

struct SubstituteInstance {
    vm: SubstituteVm,
}

const GRAPH_TARGETS: &[(u128, [u8; 32])] = &[
    (1116720u128, [0x31, 0x31, 0x70, 0x99, 0x5d, 0x90, 0xe3, 0x4c, 0x19, 0xd6, 0x45, 0x6c, 0x74, 0xe4, 0xbb, 0x45, 0xfb, 0x82, 0xe6, 0x50, 0xb1, 0x94, 0xc2, 0x91, 0x9a, 0x0a, 0x39, 0x1b, 0x63, 0xec, 0xe7, 0x1c]),
];

const MODULE_META: SubstituteModuleMeta = SubstituteModuleMeta {
    name: "85899_99792/2608@l8590028830",
    accounting_version: 2u32,
    wasm_sha256: [0x51, 0x1a, 0xef, 0xcf, 0xc5, 0xf5, 0x7e, 0xf8, 0x47, 0xb2, 0xe8, 0x26, 0x51, 0x24, 0xd7, 0x68, 0x06, 0xe9, 0x11, 0xfb, 0xcc, 0x42, 0x67, 0x35, 0x53, 0x91, 0x24, 0x24, 0x0d, 0x63, 0xbf, 0xa7],
    entry_func_name: "step",
    has_start_func: false,
    initial_memory_pages: 1usize,
    initial_table_elements: 0usize,
    static_data_end: 0usize,
    num_memories: 1usize,
    num_tables: 0usize,
    graph_targets: GRAPH_TARGETS,
};


fn instantiate_substitute() -> Box<dyn WasmSubstituteInstance> {
    let g0: i32 = 0i32;
    let g1: i32 = 0i32;
    let g2: i32 = 0i32;
    let g3: i32 = 0i32;
    let g4: i32 = 0i32;
    let g5: i32 = 0i32;
    let g6: i32 = 0i32;
    let g7: i32 = 0i32;
    let g8: i32 = 0i32;
    let g9: i32 = 0i32;
    let g10: i32 = 0i32;
    let g11: i32 = 0i32;
    let g12: i32 = 0i32;
    let g13: i32 = 0i32;
    let g14: i32 = 0i32;
    let g15: i32 = 0i32;
    let g16: i32 = 0i32;
    let g17: i32 = 0i32;
    let g18: i32 = 0i32;
    let g19: i32 = 0i32;
    let g20: i32 = 0i32;
    let g21: i32 = 0i32;
    let g22: i32 = 0i32;
    let g23: i32 = 0i32;
    let g24: i32 = 0i32;
    let g25: i32 = 0i32;
    let g26: i32 = 0i32;
    let g27: i32 = 0i32;
    let g28: i32 = 0i32;
    let g29: i32 = 0i32;
    let g30: i32 = 0i32;
    let g31: i32 = 0i32;
    let g32: i32 = 0i32;
    let g33: i32 = 0i32;
    let g34: i32 = 0i32;
    let g35: i32 = 0i32;
    let g36: i32 = 0i32;
    let g37: i32 = 0i32;
    let g38: i32 = 0i32;
    let g39: i32 = 0i32;
    let g40: i32 = 256i32;
    let memories = vec![
        WasmLinearMemory::new(1u32, None),
    ];
    let tables = vec![
    ];
    let passive_data: Vec<Option<&'static [u8]>> = vec![
    ];
    let passive_elems: Vec<Option<&'static [Option<u32>]>> = vec![
    ];
    let mut vm = SubstituteVm::new(memories, tables, passive_data, passive_elems);
    vm.heap_ptr = g40;
    vm.has_heap_ptr = true;
    vm.globals_i32 = vec![g0, g1, g2, g3, g4, g5, g6, g7, g8, g9, g10, g11, g12, g13, g14, g15, g16, g17, g18, g19, g20, g21, g22, g23, g24, g25, g26, g27, g28, g29, g30, g31, g32, g33, g34, g35, g36, g37, g38, g39];
    Box::new(SubstituteInstance { vm })
}

enum TailTarget_i32 {
    Func325(i32, i32, i32),
    Func353(i32, i32, i64, i32, i32),
    Func440(i32, i32, i64, i64, i32, i32),
}

enum TailStep_i32 {
    Done(i32),
    Tail(TailTarget_i32),
}

impl SubstituteInstance {
    #[inline(never)]
    fn tail_dispatch_i32(vm: &mut SubstituteVm, mut step_val: TailStep_i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        loop {
            match step_val {
                TailStep_i32::Done(res) => return Ok(res),
                TailStep_i32::Tail(target) => match target {
                    TailTarget_i32::Func325(p0, p1, p2) => step_val = SubstituteInstance::fn_325_step(vm, p0, p1, p2, host)?,
                    TailTarget_i32::Func353(p0, p1, p2, p3, p4) => step_val = SubstituteInstance::fn_353_step(vm, p0, p1, p2, p3, p4, host)?,
                    TailTarget_i32::Func440(p0, p1, p2, p3, p4, p5) => step_val = SubstituteInstance::fn_440_step(vm, p0, p1, p2, p3, p4, p5, host)?,
                },
            }
        }
    }

}

impl SubstituteInstance {
    #[inline(never)]
    fn fn_325_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l3 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 115usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l4 = s_i32_0;
            s_i32_0 = 1i32;
            l5 = s_i32_0;
            s_i32_0 = l1;
            l6 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l7 = s_i32_0;
            s_i32_0 = l7;
            s_i32_1 = l4;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l5;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l7;
            s_i32_1 = l6;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l7;
            l8 = s_i32_0;
            s_i32_0 = l3;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l8;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l9 = s_i64_0;
    s_i64_0 = l9;
    s_i64_1 = 4096i64;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l10 = s_i64_0;
    s_i64_0 = l9;
    s_i64_1 = l10;
    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t2 = __call_res?;
    s_i32_0 = __t2;
    l11 = s_i32_0;
    s_i32_0 = l0;
    l12 = s_i32_0;
    s_i32_0 = 0i32;
    l13 = s_i32_0;
    s_i32_0 = 0i32;
    l14 = s_i32_0;
    s_i32_0 = 0i32;
    l15 = s_i32_0;
    s_i32_0 = 0i32;
    l16 = s_i32_0;
    s_i32_0 = 0i32;
    l17 = s_i32_0;
    s_i32_0 = 0i32;
    l18 = s_i32_0;
    s_i32_0 = 0i32;
    l19 = s_i32_0;
    s_i32_0 = vm.get_i32(26usize)?;
    l20 = s_i32_0;
    s_i32_0 = 0i32;
    l21 = s_i32_0;
    s_i64_0 = 0i64;
    l22 = s_i64_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l22;
            s_i64_1 = l9;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_3;
            }
            s_i32_0 = l1;
            s_i64_1 = l22;
            s_i64_2 = 1114112i64;
            l23 = s_i64_2;
            s_i64_2 = 0i64;
            l24 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_2 = __t3;
            l25 = s_i32_2;
            s_i32_2 = l25;
            s_i64_3 = l23;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l25;
            s_i64_3 = l24;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l25;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l26 = s_i32_0;
            s_i32_0 = l26;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l27 = s_i32_0;
            s_i32_0 = l27;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l27;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l28 = s_i64_0;
                    s_i64_0 = l28;
                    s_i64_1 = l9;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l1;
                            s_i64_1 = l28;
                            s_i64_2 = 1114112i64;
                            l29 = s_i64_2;
                            s_i64_2 = 0i64;
                            l30 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_2 = __t6;
                            l31 = s_i32_2;
                            s_i32_2 = l31;
                            s_i64_3 = l29;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l31;
                            s_i64_3 = l30;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l31;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l32 = s_i32_0;
                            s_i32_0 = l11;
                            s_i32_1 = l32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            l20 = s_i32_0;
                            s_i32_0 = 1i32;
                            l21 = s_i32_0;
                            s_i64_0 = l28;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l22 = s_i64_0;
                        } else {
                            s_i32_0 = l27;
                            l20 = s_i32_0;
                            s_i32_0 = 1i32;
                            l21 = s_i32_0;
                            s_i64_0 = l28;
                            l22 = s_i64_0;
                        }
                    }
                    s_i32_0 = l15;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l17 = s_i32_0;
                        } else {
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l13;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l15;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l18;
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l14;
                        } else {
                            s_i32_0 = l15;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 271i32;
                                } else {
                                    s_i32_0 = 261i32;
                                }
                            }
                        }
                    }
                    l33 = s_i32_0;
                    s_i32_0 = l27;
                    s_i32_1 = l33;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 0i32;
                            l13 = s_i32_0;
                            s_i32_0 = 0i32;
                            l15 = s_i32_0;
                            s_i32_0 = 0i32;
                            l16 = s_i32_0;
                            s_i32_0 = 0i32;
                            l17 = s_i32_0;
                            s_i32_0 = 0i32;
                            l18 = s_i32_0;
                            s_i32_0 = 0i32;
                            l19 = s_i32_0;
                            s_i32_0 = l11;
                            s_i32_1 = l26;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = l27;
                            l20 = s_i32_0;
                            s_i32_0 = 1i32;
                            l21 = s_i32_0;
                            s_i64_0 = l22;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l22 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = l13;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l15;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l19;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l27;
                            s_i32_1 = vm.get_i32(26usize)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l26;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t9 = __call_res?;
                                    s_i32_0 = __t9;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l18;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l21;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = l20;
                                                            s_i32_1 = 616i32;
                                                            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = l20;
                                                                    s_i32_1 = 640i32;
                                                                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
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
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l15;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l16;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                    'blk_25: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l17;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l35 = s_i32_0;
                            s_i32_0 = l12;
                            s_i32_1 = l26;
                            s_i32_2 = l2;
                            s_i32_3 = l33;
                            s_i32_4 = l35;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            l36 = s_i32_0;
                            s_i32_0 = l36;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l12 = s_i32_0;
                            s_i32_0 = l36;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l36;
                                    l37 = s_i32_0;
                                    s_i32_0 = l3;
                                    vm.set_i32(2usize, s_i32_0)?;
                                    s_i32_0 = l37;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l36;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t12 = __call_res?;
                            s_i32_0 = __t12;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l11;
                                    s_i32_1 = l36;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i32_0 = l15;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                            l17 = s_i32_0;
                                        } else {
                                        }
                                    }
                                    s_i32_0 = vm.get_i32(26usize)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = 1i32;
                                    l21 = s_i32_0;
                                    s_i64_0 = l22;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l22 = s_i64_0;
                                    continue 'blk_4;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l15;
                    'blk_29: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l17 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = l27;
                    l20 = s_i32_0;
                    s_i32_0 = 1i32;
                    l21 = s_i32_0;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l27;
            s_i32_1 = 246i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l27;
                    s_i32_1 = 247i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_31: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l13 = s_i32_0;
                    s_i32_0 = 248i32;
                    l14 = s_i32_0;
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l27;
                    l20 = s_i32_0;
                    s_i32_0 = 1i32;
                    l21 = s_i32_0;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l27;
            s_i32_1 = 249i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l27;
                    s_i32_1 = 250i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l13 = s_i32_0;
                    s_i32_0 = 251i32;
                    l14 = s_i32_0;
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    vm.deduct_1(host)?;
                    s_i32_0 = l27;
                    l20 = s_i32_0;
                    s_i32_0 = 1i32;
                    l21 = s_i32_0;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l27;
            s_i32_1 = 270i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    vm.deduct_1(host)?;
                    s_i32_0 = 1i32;
                    l15 = s_i32_0;
                    s_i32_0 = 0i32;
                    l16 = s_i32_0;
                    s_i32_0 = 0i32;
                    l17 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l22;
                    s_i64_2 = l9;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 3usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l1;
                            l39 = s_i32_0;
                            s_i64_0 = l22;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l40 = s_i64_0;
                            s_i32_0 = l38;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l41 = s_i64_0;
                            s_i64_0 = l40;
                            s_i64_1 = l41;
                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l41;
                                    s_i32_1 = l39;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_37: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                    l42 = s_i32_0;
                                    s_i32_0 = l39;
                                    s_i64_1 = l40;
                                    s_i64_2 = l41;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t14 = __call_res?;
                                    s_i32_0 = __t14;
                                    l43 = s_i32_0;
                                    s_i32_0 = 8i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t15 = __call_res?;
                                    s_i32_0 = __t15;
                                    l44 = s_i32_0;
                                    s_i32_0 = l44;
                                    s_i32_1 = l42;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                    s_i32_1 = l43;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l44;
                                } else {
                                    s_i32_0 = 0i32;
                                    l45 = s_i32_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t16 = __call_res?;
                                    s_i32_0 = __t16;
                                    l46 = s_i32_0;
                                    s_i32_0 = l46;
                                    s_i32_1 = l46;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l46;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l46;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l46;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l46;
                                    l47 = s_i32_0;
                                    s_i32_0 = 8i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t17 = __call_res?;
                                    s_i32_0 = __t17;
                                    l48 = s_i32_0;
                                    s_i32_0 = l48;
                                    s_i32_1 = l45;
                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l48;
                                    s_i32_1 = l47;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l48;
                                }
                            }
                            l49 = s_i32_0;
                            s_i32_0 = l49;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l49;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    l50 = s_i32_0;
                                    s_i32_0 = l11;
                                    s_i32_1 = l50;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                } else {
                                }
                            }
                            s_i32_0 = 1i32;
                            l16 = s_i32_0;
                            s_i32_0 = l38;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = 1i32;
                            l21 = s_i32_0;
                            s_i32_0 = l38;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            l22 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                    s_i32_0 = l27;
                    l20 = s_i32_0;
                    s_i32_0 = 1i32;
                    l21 = s_i32_0;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l27;
            s_i32_1 = 260i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            vm.deduct_1(host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = l1;
                    s_i64_1 = l22;
                    s_i64_2 = 1i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l51 = s_i64_2;
                    s_i64_2 = 0i64;
                    l52 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_2 = __t18;
                    l53 = s_i32_2;
                    s_i32_2 = l53;
                    s_i64_3 = l51;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l53;
                    s_i64_3 = l52;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l53;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l54 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l22;
                    s_i64_2 = 2i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l55 = s_i64_2;
                    s_i64_2 = 0i64;
                    l56 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_2 = __t21;
                    l57 = s_i32_2;
                    s_i32_2 = l57;
                    s_i64_3 = l55;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l57;
                    s_i64_3 = l56;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l57;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l58 = s_i32_0;
                    s_i32_0 = l1;
                    s_i64_1 = l22;
                    s_i64_2 = 3i64;
                    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
                    s_i64_2 = 1114112i64;
                    l59 = s_i64_2;
                    s_i64_2 = 0i64;
                    l60 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_2 = __t24;
                    l61 = s_i32_2;
                    s_i32_2 = l61;
                    s_i64_3 = l59;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l61;
                    s_i64_3 = l60;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l61;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t25 = __call_res?;
                    s_i32_0 = __t25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l62 = s_i32_0;
                    s_i32_0 = l11;
                    s_i32_1 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i32_0 = l54;
                    s_i32_1 = 262i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_40: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l58;
                            s_i32_1 = 280i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_41: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                            l18 = s_i32_0;
                            s_i32_0 = l54;
                            s_i32_1 = 640i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_42: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l54;
                                    s_i32_1 = 262i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_43: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l58;
                                            s_i32_1 = 640i32;
                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                            'blk_44: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l58;
                                                    s_i32_1 = 310i32;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = l62;
                                                            s_i32_1 = 640i32;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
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
                            l19 = s_i32_0;
                            s_i32_0 = l19;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            'blk_46: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l54;
                                    s_i32_1 = 262i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_47: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l1;
                                    s_i64_1 = l22;
                                    s_i64_2 = l9;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 4usize, s_i32_0, s_i64_1, s_i64_2, host);
                                    vm.exit_call();
                                    let __t27 = __call_res?;
                                    s_i32_0 = __t27;
                                    l63 = s_i32_0;
                                    s_i32_0 = l63;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                    'blk_48: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l1;
                                            l64 = s_i32_0;
                                            s_i64_0 = l22;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l65 = s_i64_0;
                                            s_i32_0 = l63;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                            l66 = s_i64_0;
                                            s_i64_0 = l65;
                                            s_i64_1 = l66;
                                            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                            'blk_49: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = l66;
                                                    s_i32_1 = l64;
                                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                                                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                    l67 = s_i32_0;
                                                    s_i32_0 = l64;
                                                    s_i64_1 = l65;
                                                    s_i64_2 = l66;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                                                    vm.exit_call();
                                                    let __t28 = __call_res?;
                                                    s_i32_0 = __t28;
                                                    l68 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t29 = __call_res?;
                                                    s_i32_0 = __t29;
                                                    l69 = s_i32_0;
                                                    s_i32_0 = l69;
                                                    s_i32_1 = l67;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l69;
                                                    s_i32_1 = l68;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l69;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                    l70 = s_i32_0;
                                                    s_i32_0 = 16i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t30 = __call_res?;
                                                    s_i32_0 = __t30;
                                                    l71 = s_i32_0;
                                                    s_i32_0 = l71;
                                                    s_i32_1 = l71;
                                                    s_i32_2 = 16i32;
                                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l71;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l71;
                                                    s_i32_1 = 0i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                                    s_i32_0 = l71;
                                                    s_i32_1 = 1i32;
                                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                                    s_i32_0 = l71;
                                                    l72 = s_i32_0;
                                                    s_i32_0 = 8i32;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                                    vm.exit_call();
                                                    let __t31 = __call_res?;
                                                    s_i32_0 = __t31;
                                                    l73 = s_i32_0;
                                                    s_i32_0 = l73;
                                                    s_i32_1 = l70;
                                                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                                    s_i32_0 = l73;
                                                    s_i32_1 = l72;
                                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                                    s_i32_0 = l73;
                                                }
                                            }
                                            l74 = s_i32_0;
                                            s_i32_0 = l74;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = l74;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    l75 = s_i32_0;
                                                    s_i32_0 = l11;
                                                    s_i32_1 = l75;
                                                    vm.enter_call()?;
                                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                                    vm.exit_call();
                                                    __call_res?;
                                                } else {
                                                }
                                            }
                                            s_i32_0 = 263i32;
                                            l20 = s_i32_0;
                                            s_i32_0 = 1i32;
                                            l21 = s_i32_0;
                                            s_i32_0 = l63;
                                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                                            l22 = s_i64_0;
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
                    s_i32_0 = l27;
                    l20 = s_i32_0;
                    s_i32_0 = 1i32;
                    l21 = s_i32_0;
                    s_i64_0 = l22;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l22 = s_i64_0;
                    continue 'blk_4;
                } else {
                }
            }
            s_i32_0 = l27;
            s_i32_1 = vm.get_i32(26usize)?;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_52: {
                if s_i32_0 != 0 {
                    s_i32_0 = l26;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 116usize, s_i32_0, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_53: {
                if s_i32_0 != 0 {
                    s_i32_0 = l12;
                    s_i32_1 = l26;
                    s_i32_2 = l2;
                    s_i32_3 = l21;
                    s_i32_4 = l20;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i32_i32_ret_i32(vm, 2usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    l76 = s_i32_0;
                    s_i32_0 = l76;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l12 = s_i32_0;
                    s_i32_0 = l76;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 2i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_0 = __t34;
                    'blk_54: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l76;
                            l77 = s_i32_0;
                            s_i32_0 = l3;
                            vm.set_i32(2usize, s_i32_0)?;
                            s_i32_0 = l77;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l76;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    'blk_55: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l11;
                            s_i32_1 = l76;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_0 = vm.get_i32(26usize)?;
                            l20 = s_i32_0;
                            s_i32_0 = 1i32;
                            l21 = s_i32_0;
                            s_i64_0 = l22;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l22 = s_i64_0;
                            continue 'blk_4;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = l11;
            s_i32_1 = l26;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = l27;
            l20 = s_i32_0;
            s_i32_0 = 1i32;
            l21 = s_i32_0;
            s_i64_0 = l22;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l22 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = l12;
    l78 = s_i32_0;
    s_i32_0 = 1i32;
    l79 = s_i32_0;
    s_i32_0 = l11;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 173usize, s_i32_0, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_0 = __t36;
    l80 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_0 = __t37;
    l81 = s_i32_0;
    s_i32_0 = l81;
    s_i32_1 = l78;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l81;
    s_i32_1 = l79;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l81;
    s_i32_1 = l80;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l81;
    l82 = s_i32_0;
    s_i32_0 = l3;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l82;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_325(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_325_step(vm, p0, p1, p2, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    fn fn_351(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l5 = s_i32_0;
    s_i32_0 = l1;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 77usize, s_i32_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l6 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l6;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t1 = __call_res?;
    s_i32_0 = __t1;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l3;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l4;
                    s_i32_1 = 616i32;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 55usize, s_i32_0, host);
                            vm.exit_call();
                            let __t2 = __call_res?;
                            s_i32_0 = __t2;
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
    l7 = s_i32_0;
    s_i32_0 = l7;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l8 = s_i32_0;
            s_i32_0 = 0i32;
            l9 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l10;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l12 = s_i32_0;
            s_i32_0 = l12;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = l9;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l12;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l12;
            l13 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l13;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    l14 = s_i32_0;
    s_i32_0 = l14;
    s_i32_1 = l6;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 128usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    l15 = s_i32_0;
    s_i32_0 = l15;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = l15;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l16;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l15;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = l17;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 129usize, s_i32_0, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l17;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 127usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l17;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 128usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l17;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 134usize, s_i32_0, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                        }
                    }
                }
            }
        }
    }
    l18 = s_i32_0;
    s_i32_0 = l18;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l14;
            l19 = s_i32_0;
            s_i32_0 = 0i32;
            l20 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l21 = s_i32_0;
            s_i32_0 = l21;
            s_i32_1 = l21;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l21;
            l22 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            l23 = s_i32_0;
            s_i32_0 = l23;
            s_i32_1 = l19;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l23;
            s_i32_1 = l20;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l23;
            s_i32_1 = l22;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l23;
            l24 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l24;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l14;
    l25 = s_i32_0;
    s_i32_0 = l17;
    l26 = s_i32_0;
    s_i32_0 = l2;
    s_i32_1 = l6;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t13 = __call_res?;
    s_i32_0 = __t13;
    l27 = s_i32_0;
    s_i32_0 = l5;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l25;
    s_i32_1 = l26;
    s_i32_2 = l27;
    let __t14 = s_i32_0;
    let __t15 = s_i32_1;
    let __t16 = s_i32_2;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func325(__t14, __t15, __t16)), host);
    }

    #[inline(never)]
    fn fn_353_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_4: i64 = 0i64;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l5 = s_i32_0;
    s_i32_0 = l0;
    l6 = s_i32_0;
    s_i64_0 = l2;
    l7 = s_i64_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i64_ret_i32(vm, 13usize, s_i64_0, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    l8 = s_i32_0;
    s_i32_0 = l1;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    l9 = s_i64_0;
    s_i64_0 = 0i64;
    l10 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l10;
            s_i64_1 = l9;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_1;
            }
            s_i32_0 = l1;
            s_i64_1 = l10;
            s_i64_2 = 1114112i64;
            l11 = s_i64_2;
            s_i64_2 = 0i64;
            l12 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_2 = __t1;
            l13 = s_i32_2;
            s_i32_2 = l13;
            s_i64_3 = l11;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l13;
            s_i64_3 = l12;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l14 = s_i32_0;
            s_i32_0 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = 255i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l15;
                    s_i32_1 = 2239i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l8;
                    s_i32_1 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l16 = s_i64_0;
                    s_i64_0 = l16;
                    s_i64_1 = l9;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l8;
                            s_i32_1 = l1;
                            s_i64_2 = l16;
                            s_i64_3 = 1114112i64;
                            l17 = s_i64_3;
                            s_i64_3 = 0i64;
                            l18 = s_i64_3;
                            s_i32_3 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_3, host);
                            vm.exit_call();
                            let __t4 = __call_res?;
                            s_i32_3 = __t4;
                            l19 = s_i32_3;
                            s_i32_3 = l19;
                            s_i64_4 = l17;
                            ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
                            s_i32_3 = l19;
                            s_i64_4 = l18;
                            ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
                            s_i32_3 = l19;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_1, s_i64_2, s_i32_3, host);
                            vm.exit_call();
                            let __t5 = __call_res?;
                            s_i32_1 = __t5;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l16;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l10 = s_i64_0;
                        } else {
                            s_i64_0 = l16;
                            l10 = s_i64_0;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l15;
            s_i32_1 = 203i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l15;
                    s_i32_1 = 6i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l15;
                    s_i32_1 = 203i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 204i32;
                        } else {
                            s_i32_0 = 7i32;
                        }
                    }
                    l20 = s_i32_0;
                    s_i32_0 = l8;
                    s_i32_1 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l10 = s_i64_0;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            s_i64_0 = l10;
                            s_i64_1 = l9;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            if s_i32_0 != 0 {
                                break 'blk_9;
                            }
                            s_i32_0 = l1;
                            s_i64_1 = l10;
                            s_i64_2 = 1114112i64;
                            l21 = s_i64_2;
                            s_i64_2 = 0i64;
                            l22 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                            vm.exit_call();
                            let __t6 = __call_res?;
                            s_i32_2 = __t6;
                            l23 = s_i32_2;
                            s_i32_2 = l23;
                            s_i64_3 = l21;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l23;
                            s_i64_3 = l22;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l23;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t7 = __call_res?;
                            s_i32_0 = __t7;
                            l24 = s_i32_0;
                            s_i32_0 = l8;
                            s_i32_1 = l24;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l10;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l10 = s_i64_0;
                            s_i32_0 = l24;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                            vm.exit_call();
                            let __t8 = __call_res?;
                            s_i32_0 = __t8;
                            s_i32_1 = l20;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_11: {
                                if s_i32_0 != 0 {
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
            s_i32_0 = l15;
            s_i32_1 = 270i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = l8;
                    s_i32_1 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l10 = s_i64_0;
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            s_i64_0 = l10;
                            s_i64_1 = l9;
                            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                            if s_i32_0 != 0 {
                                break 'blk_13;
                            }
                            s_i32_0 = l1;
                            s_i64_1 = l10;
                            s_i64_2 = 1114112i64;
                            l25 = s_i64_2;
                            s_i64_2 = 0i64;
                            l26 = s_i64_2;
                            s_i32_2 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                            vm.exit_call();
                            let __t9 = __call_res?;
                            s_i32_2 = __t9;
                            l27 = s_i32_2;
                            s_i32_2 = l27;
                            s_i64_3 = l25;
                            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                            s_i32_2 = l27;
                            s_i64_3 = l26;
                            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                            s_i32_2 = l27;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                            vm.exit_call();
                            let __t10 = __call_res?;
                            s_i32_0 = __t10;
                            l28 = s_i32_0;
                            s_i32_0 = l28;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                            vm.exit_call();
                            let __t11 = __call_res?;
                            s_i32_0 = __t11;
                            l29 = s_i32_0;
                            s_i32_0 = l29;
                            s_i32_1 = 255i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l29;
                                    s_i32_1 = 2239i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l8;
                                    s_i32_1 = l28;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l10;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l30 = s_i64_0;
                                    s_i64_0 = l30;
                                    s_i64_1 = l9;
                                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = l8;
                                            s_i32_1 = l1;
                                            s_i64_2 = l30;
                                            s_i64_3 = 1114112i64;
                                            l31 = s_i64_3;
                                            s_i64_3 = 0i64;
                                            l32 = s_i64_3;
                                            s_i32_3 = 16i32;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_3, host);
                                            vm.exit_call();
                                            let __t12 = __call_res?;
                                            s_i32_3 = __t12;
                                            l33 = s_i32_3;
                                            s_i32_3 = l33;
                                            s_i64_4 = l31;
                                            ops::i64_store(vm, 0, s_i32_3, 0u32, s_i64_4)?;
                                            s_i32_3 = l33;
                                            s_i64_4 = l32;
                                            ops::i64_store(vm, 0, s_i32_3, 8u32, s_i64_4)?;
                                            s_i32_3 = l33;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_1, s_i64_2, s_i32_3, host);
                                            vm.exit_call();
                                            let __t13 = __call_res?;
                                            s_i32_1 = __t13;
                                            vm.enter_call()?;
                                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                                            vm.exit_call();
                                            __call_res?;
                                            s_i64_0 = l30;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                            l10 = s_i64_0;
                                        } else {
                                            s_i64_0 = l30;
                                            l10 = s_i64_0;
                                        }
                                    }
                                    continue 'blk_14;
                                } else {
                                }
                            }
                            s_i32_0 = l8;
                            s_i32_1 = l28;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l10;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l10 = s_i64_0;
                            s_i32_0 = l29;
                            s_i32_1 = 271i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_18: {
                                if s_i32_0 != 0 {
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
            s_i32_0 = l15;
            s_i32_1 = vm.get_i32(26usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = l15;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 54usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l6;
                            s_i32_1 = l14;
                            s_i32_2 = l14;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 77usize, s_i32_2, host);
                            vm.exit_call();
                            let __t15 = __call_res?;
                            s_i32_2 = __t15;
                            s_i64_3 = l7;
                            s_i32_4 = l3;
                            s_i32_5 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                            vm.exit_call();
                            let __t16 = __call_res?;
                            s_i32_0 = __t16;
                            l34 = s_i32_0;
                            s_i32_0 = l34;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = l34;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t17 = __call_res?;
                            s_i32_0 = __t17;
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l6;
                                    l35 = s_i32_0;
                                    s_i32_0 = 0i32;
                                    l36 = s_i32_0;
                                    s_i32_0 = l34;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t18 = __call_res?;
                                    s_i32_0 = __t18;
                                    l38 = s_i32_0;
                                    s_i32_0 = l38;
                                    s_i32_1 = l35;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l38;
                                    s_i32_1 = l36;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l38;
                                    s_i32_1 = l37;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l38;
                                    l39 = s_i32_0;
                                    s_i32_0 = l5;
                                    vm.set_i32(2usize, s_i32_0)?;
                                    s_i32_0 = l39;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l34;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t19 = __call_res?;
                            s_i32_0 = __t19;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l8;
                                    s_i32_1 = l34;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l10;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l10 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l15;
                    s_i32_1 = 1927i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l15;
                            s_i32_1 = 260i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l7;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l7 = s_i64_0;
                        } else {
                            s_i32_0 = l15;
                            s_i32_1 = 1928i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = l15;
                                    s_i32_1 = 261i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l7;
                                    s_i64_1 = 0i64;
                                    s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l7;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                    l7 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    s_i32_0 = l8;
                    s_i32_1 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 59usize, s_i32_0, host);
            vm.exit_call();
            let __t20 = __call_res?;
            s_i32_0 = __t20;
            l40 = s_i32_0;
            s_i32_0 = l40;
            s_i32_1 = vm.get_i32(26usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
            'blk_28: {
                if s_i32_0 != 0 {
                    s_i32_0 = l40;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 53usize, s_i32_0, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_0 = __t21;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_29: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l6;
                            s_i32_1 = l14;
                            s_i32_2 = l14;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 77usize, s_i32_2, host);
                            vm.exit_call();
                            let __t22 = __call_res?;
                            s_i32_2 = __t22;
                            s_i64_3 = l7;
                            s_i32_4 = l3;
                            s_i32_5 = l4;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                            vm.exit_call();
                            let __t23 = __call_res?;
                            s_i32_0 = __t23;
                            l41 = s_i32_0;
                            s_i32_0 = l41;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = l41;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            s_i32_1 = 2i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t24 = __call_res?;
                            s_i32_0 = __t24;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l6;
                                    l42 = s_i32_0;
                                    s_i32_0 = 0i32;
                                    l43 = s_i32_0;
                                    s_i32_0 = l41;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = 12i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t25 = __call_res?;
                                    s_i32_0 = __t25;
                                    l45 = s_i32_0;
                                    s_i32_0 = l45;
                                    s_i32_1 = l42;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l45;
                                    s_i32_1 = l43;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l45;
                                    s_i32_1 = l44;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l45;
                                    l46 = s_i32_0;
                                    s_i32_0 = l5;
                                    vm.set_i32(2usize, s_i32_0)?;
                                    s_i32_0 = l46;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                            s_i32_0 = l41;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                            vm.deduct_1(host)?;
                            s_i32_1 = 1i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t26 = __call_res?;
                            s_i32_0 = __t26;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l8;
                                    s_i32_1 = l41;
                                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                                    vm.exit_call();
                                    __call_res?;
                                    s_i64_0 = l10;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l10 = s_i64_0;
                                    continue 'blk_2;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = l8;
                    s_i32_1 = l14;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 77usize, s_i32_0, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l47 = s_i32_0;
            s_i32_0 = l47;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 117usize, s_i32_0, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            'blk_32: {
                if s_i32_0 != 0 {
                    s_i32_0 = l6;
                    s_i32_1 = l14;
                    s_i32_2 = l47;
                    s_i64_3 = l7;
                    s_i32_4 = l3;
                    s_i32_5 = l4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l48 = s_i32_0;
                    s_i32_0 = l48;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = l48;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    'blk_33: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l48;
                            l49 = s_i32_0;
                            s_i32_0 = l5;
                            vm.set_i32(2usize, s_i32_0)?;
                            s_i32_0 = l49;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l8;
                    s_i32_1 = l48;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = l10;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l10 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = l47;
            s_i32_1 = vm.get_i32(30usize)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 10usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_0 = l47;
                    s_i32_1 = vm.get_i32(34usize)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 13usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i32_0 = l6;
                    s_i32_1 = l14;
                    s_i32_2 = l47;
                    s_i64_3 = l7;
                    s_i32_4 = l3;
                    s_i32_5 = l4;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_i64_i32_i32_ret_i32(vm, 0usize, s_i32_0, s_i32_1, s_i32_2, s_i64_3, s_i32_4, s_i32_5, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_0 = __t32;
                    l50 = s_i32_0;
                    s_i32_0 = l50;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = l50;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 2i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l6;
                            l51 = s_i32_0;
                            s_i32_0 = 0i32;
                            l52 = s_i32_0;
                            s_i32_0 = l50;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = 12i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            l54 = s_i32_0;
                            s_i32_0 = l54;
                            s_i32_1 = l51;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l54;
                            s_i32_1 = l52;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l54;
                            s_i32_1 = l53;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l54;
                            l55 = s_i32_0;
                            s_i32_0 = l5;
                            vm.set_i32(2usize, s_i32_0)?;
                            s_i32_0 = l55;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                        }
                    }
                    s_i32_0 = l50;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
                    s_i32_1 = 1i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l8;
                            s_i32_1 = l50;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 4usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = l10;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l10 = s_i64_0;
                            continue 'blk_2;
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = l8;
            s_i32_1 = l14;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_void(vm, 2usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            __call_res?;
            s_i64_0 = l10;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l10 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = l6;
    l56 = s_i32_0;
    s_i32_0 = 1i32;
    l57 = s_i32_0;
    s_i32_0 = l8;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 173usize, s_i32_0, host);
    vm.exit_call();
    let __t36 = __call_res?;
    s_i32_0 = __t36;
    l58 = s_i32_0;
    s_i32_0 = 12i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t37 = __call_res?;
    s_i32_0 = __t37;
    l59 = s_i32_0;
    s_i32_0 = l59;
    s_i32_1 = l56;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l59;
    s_i32_1 = l57;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l59;
    s_i32_1 = l58;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l59;
    l60 = s_i32_0;
    s_i32_0 = l5;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l60;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_353(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_353_step(vm, p0, p1, p2, p3, p4, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

    #[inline(never)]
    fn fn_364(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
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
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l6 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i32_0 = __t0;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l0;
            l7 = s_i32_0;
            s_i32_0 = 0i32;
            l8 = s_i32_0;
            s_i32_0 = 47i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l9 = s_i32_0;
            s_i32_0 = l9;
            s_i32_1 = l9;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 31i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i64_1 = 8675375877181372739i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l9;
            s_i64_1 = 2334956330750468464i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l9;
            s_i64_1 = 4708267568373264999i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l9;
            s_i32_1 = 83i32;
            ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 77i32;
            ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 32i32;
            ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 111i32;
            ops::i32_store8(vm, 0, s_i32_0, 44u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 100i32;
            ops::i32_store8(vm, 0, s_i32_0, 45u32, s_i32_1)?;
            s_i32_0 = l9;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 46u32, s_i32_1)?;
            s_i32_0 = l9;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l10 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l11 = s_i32_0;
            s_i32_0 = l11;
            s_i32_1 = l7;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l8;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l11;
            s_i32_1 = l10;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l11;
            l12 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l12;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l0;
    l13 = s_i32_0;
    s_i32_0 = l13;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 128usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t4 = __call_res?;
    s_i32_0 = __t4;
    l14 = s_i32_0;
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 2i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_0 = __t5;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l13;
            l15 = s_i32_0;
            s_i32_0 = 0i32;
            l16 = s_i32_0;
            s_i32_0 = l14;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l17 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_0 = __t6;
            l18 = s_i32_0;
            s_i32_0 = l18;
            s_i32_1 = l15;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l16;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l18;
            s_i32_1 = l17;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l18;
            l19 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l19;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_1 = 1i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l13;
            l20 = s_i32_0;
            s_i32_0 = 0i32;
            l21 = s_i32_0;
            s_i32_0 = 54i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_0 = __t8;
            l22 = s_i32_0;
            s_i32_0 = l22;
            s_i32_1 = l22;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 38i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 38i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i64_1 = 4708267568373264967i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l22;
            s_i64_1 = 2334382411613228371i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l22;
            s_i64_1 = 7598543892943762281i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l22;
            s_i64_1 = 7955925892589447022i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l22;
            s_i32_1 = 97i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 99i32;
            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 116i32;
            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 105i32;
            ops::i32_store8(vm, 0, s_i32_0, 51u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 118i32;
            ops::i32_store8(vm, 0, s_i32_0, 52u32, s_i32_1)?;
            s_i32_0 = l22;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 53u32, s_i32_1)?;
            s_i32_0 = l22;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            l23 = s_i32_0;
            s_i32_0 = 12i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l24 = s_i32_0;
            s_i32_0 = l24;
            s_i32_1 = l20;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l24;
            s_i32_1 = l21;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l24;
            s_i32_1 = l23;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l24;
            l25 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l25;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l14;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
    l26 = s_i32_0;
    s_i32_0 = l26;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i64_0 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = 3i64;
    s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = l26;
            s_i64_1 = 0i64;
            s_i64_2 = 1114112i64;
            l27 = s_i64_2;
            s_i64_2 = 0i64;
            l28 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_2 = __t11;
            l29 = s_i32_2;
            s_i32_2 = l29;
            s_i64_3 = l27;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l29;
            s_i64_3 = l28;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l29;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t12 = __call_res?;
            s_i32_0 = __t12;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t13 = __call_res?;
            s_i32_0 = __t13;
            s_i32_1 = 586i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = l26;
                    s_i64_1 = 1i64;
                    s_i64_2 = 1114112i64;
                    l30 = s_i64_2;
                    s_i64_2 = 0i64;
                    l31 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_2 = __t14;
                    l32 = s_i32_2;
                    s_i32_2 = l32;
                    s_i64_3 = l30;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l32;
                    s_i64_3 = l31;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_0 = __t15;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    s_i32_1 = 615i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t17 = __call_res?;
    s_i32_0 = __t17;
    l35 = s_i32_0;
    s_i32_0 = l35;
    s_i32_1 = l35;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l35;
    s_i32_1 = 0i32;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l35;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l35;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l35;
    l34 = s_i32_0;
    s_i32_0 = l4;
    s_i32_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t18 = __call_res?;
    s_i32_0 = __t18;
    l36 = s_i32_0;
    s_i32_0 = l5;
    l37 = s_i32_0;
    s_i32_0 = l33;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l5;
            s_i32_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 114usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t19 = __call_res?;
            s_i32_0 = __t19;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    l38 = s_i32_0;
                    s_i32_0 = 0i32;
                    l39 = s_i32_0;
                    s_i32_0 = 44i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l40 = s_i32_0;
                    s_i32_0 = l40;
                    s_i32_1 = l40;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i64_1 = 8675375877181372739i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l40;
                    s_i64_1 = 2334956330750468464i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l40;
                    s_i64_1 = 4708267568373264999i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 83i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 77i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 32i32;
                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                    s_i32_0 = l40;
                    s_i32_1 = 31i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
                    vm.exit_call();
                    let __t21 = __call_res?;
                    s_i32_1 = __t21;
                    l41 = s_i32_1;
                    s_i32_1 = l41;
                    s_i32_2 = l41;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 15i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i64_2 = 7526395108282430574i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 111i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 114i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 104i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 97i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
                    s_i32_1 = l41;
                    s_i32_2 = 100i32;
                    ops::i32_store8(vm, 0, s_i32_1, 30u32, s_i32_2)?;
                    s_i32_1 = l41;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t22 = __call_res?;
                    s_i32_0 = __t22;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
                    vm.exit_call();
                    let __t23 = __call_res?;
                    s_i32_0 = __t23;
                    l42 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t24 = __call_res?;
                    s_i32_0 = __t24;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                    s_i32_1 = l38;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l43;
                    s_i32_1 = l39;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l43;
                    s_i32_1 = l42;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l43;
                    l44 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l44;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l5;
            s_i32_1 = l2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 110usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l37 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l1;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 133usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t26 = __call_res?;
            s_i32_0 = __t26;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 148usize, s_i32_0, host);
            vm.exit_call();
            let __t27 = __call_res?;
            s_i32_0 = __t27;
            l45 = s_i32_0;
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t28 = __call_res?;
            s_i32_0 = __t28;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    l46 = s_i32_0;
                    s_i32_0 = 0i32;
                    l47 = s_i32_0;
                    s_i32_0 = l45;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l48 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t29 = __call_res?;
                    s_i32_0 = __t29;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                    s_i32_1 = l46;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = l47;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l49;
                    s_i32_1 = l48;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l49;
                    l50 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l50;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 1i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 166usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t30 = __call_res?;
            s_i32_0 = __t30;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    l51 = s_i32_0;
                    s_i32_0 = 0i32;
                    l52 = s_i32_0;
                    s_i32_0 = 40i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t31 = __call_res?;
                    s_i32_0 = __t31;
                    l53 = s_i32_0;
                    s_i32_0 = l53;
                    s_i32_1 = l53;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l53;
                    s_i32_1 = 24i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l53;
                    s_i32_1 = 24i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l53;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l53;
                    s_i64_1 = 7954799949753971271i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l53;
                    s_i64_1 = 8314040875788560756i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l53;
                    s_i64_1 = 7598807740088020512i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l53;
                    s_i32_1 = 29i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
                    vm.exit_call();
                    let __t32 = __call_res?;
                    s_i32_1 = __t32;
                    l54 = s_i32_1;
                    s_i32_1 = l54;
                    s_i32_2 = l54;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 13i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i64_2 = 2327608122520135030i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 100i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 111i32;
                    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                    s_i32_1 = l54;
                    s_i32_2 = 109i32;
                    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                    s_i32_1 = l54;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t33 = __call_res?;
                    s_i32_0 = __t33;
                    s_i32_1 = 24i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
                    vm.exit_call();
                    let __t34 = __call_res?;
                    s_i32_1 = __t34;
                    l55 = s_i32_1;
                    s_i32_1 = l55;
                    s_i32_2 = l55;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l55;
                    s_i32_2 = 8i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l55;
                    s_i32_2 = 8i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    vm.deduct_1(host)?;
                    s_i32_1 = l55;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l55;
                    s_i64_2 = 7957695015293251440i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l55;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t35 = __call_res?;
                    s_i32_0 = __t35;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
                    vm.exit_call();
                    let __t36 = __call_res?;
                    s_i32_0 = __t36;
                    l56 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t37 = __call_res?;
                    s_i32_0 = __t37;
                    l57 = s_i32_0;
                    s_i32_0 = l57;
                    s_i32_1 = l51;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l57;
                    s_i32_1 = l52;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l57;
                    s_i32_1 = l56;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l57;
                    l58 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l58;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l45;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l34 = s_i32_0;
        } else {
            s_i32_0 = l13;
            s_i32_1 = l26;
            s_i32_2 = l2;
            l59 = s_i32_2;
            s_i32_2 = 20i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_2 = __t38;
            l60 = s_i32_2;
            s_i32_2 = l60;
            s_i32_3 = l60;
            s_i32_4 = 16i32;
            s_i32_3 = ops::i32_add(s_i32_3, s_i32_4);
            ops::i32_store(vm, 0, s_i32_2, 0u32, s_i32_3)?;
            s_i32_2 = l60;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 4u32, s_i32_3)?;
            s_i32_2 = l60;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 8u32, s_i32_3)?;
            s_i32_2 = l60;
            s_i32_3 = 1i32;
            ops::i32_store(vm, 0, s_i32_2, 12u32, s_i32_3)?;
            s_i32_2 = l60;
            s_i32_3 = l59;
            ops::i32_store(vm, 0, s_i32_2, 16u32, s_i32_3)?;
            s_i32_2 = l60;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 8usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l61 = s_i32_0;
            s_i32_0 = l61;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = l61;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_1 = 2i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 164usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_0 = __t40;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = l13;
                    l62 = s_i32_0;
                    s_i32_0 = 0i32;
                    l63 = s_i32_0;
                    s_i32_0 = l61;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l64 = s_i32_0;
                    s_i32_0 = 12i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t41 = __call_res?;
                    s_i32_0 = __t41;
                    l65 = s_i32_0;
                    s_i32_0 = l65;
                    s_i32_1 = l62;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l65;
                    s_i32_1 = l63;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l65;
                    s_i32_1 = l64;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l65;
                    l66 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l66;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l61;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l34 = s_i32_0;
        }
    }
    s_i32_0 = l34;
    s_i64_1 = l3;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 15usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_0 = __t42;
    l67 = s_i32_0;
    s_i32_0 = l13;
    l68 = s_i32_0;
    s_i32_0 = l67;
    l69 = s_i32_0;
    s_i64_0 = l3;
    l70 = s_i64_0;
    s_i32_0 = l36;
    l71 = s_i32_0;
    s_i32_0 = l37;
    l72 = s_i32_0;
    s_i32_0 = l6;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l68;
    s_i32_1 = l69;
    s_i64_2 = l70;
    s_i32_3 = l71;
    s_i32_4 = l72;
    let __t43 = s_i32_0;
    let __t44 = s_i32_1;
    let __t45 = s_i64_2;
    let __t46 = s_i32_3;
    let __t47 = s_i32_4;
    return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func353(__t43, __t44, __t45, __t46, __t47)), host);
    }

    #[inline(never)]
    fn fn_436(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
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
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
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
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l5 = s_i32_0;
    s_i32_0 = l0;
    l6 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l2;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l7 = s_i64_0;
    s_i64_0 = l7;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l8 = s_i32_0;
            s_i32_0 = 0i32;
            l9 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_0 = __t1;
            l10 = s_i32_0;
            s_i32_0 = l10;
            s_i32_1 = l10;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l10;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l10;
            l11 = s_i32_0;
            s_i64_0 = l2;
            l12 = s_i64_0;
            s_i32_0 = 40i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            l13 = s_i32_0;
            s_i32_0 = l13;
            s_i32_1 = l13;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 24i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 24i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l13;
            s_i64_1 = 2334956331002456397i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l13;
            s_i64_1 = 8675375877332951414i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l13;
            s_i64_1 = 7957695011165139568i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l13;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            l14 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l15 = s_i32_0;
            s_i32_0 = l15;
            s_i32_1 = l8;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l9;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i32_1 = l11;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l15;
            s_i64_1 = l12;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l15;
            s_i32_1 = l14;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l15;
            l16 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l16;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l7;
    s_i64_2 = 1114112i64;
    l17 = s_i64_2;
    s_i64_2 = 0i64;
    l18 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
    vm.exit_call();
    let __t5 = __call_res?;
    s_i32_2 = __t5;
    l19 = s_i32_2;
    s_i32_2 = l19;
    s_i64_3 = l17;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l19;
    s_i64_3 = l18;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l19;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t6 = __call_res?;
    s_i32_0 = __t6;
    l20 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l7;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t7 = __call_res?;
    s_i32_0 = __t7;
    l21 = s_i32_0;
    s_i32_0 = l21;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l21;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l22 = s_i32_0;
            s_i32_0 = l1;
            l23 = s_i32_0;
            s_i64_0 = l7;
            l24 = s_i64_0;
            s_i32_0 = l22;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l25 = s_i64_0;
            s_i64_0 = l24;
            s_i64_1 = l25;
            s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i64_0 = l25;
                    s_i32_1 = l23;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l26 = s_i32_0;
                    s_i32_0 = l23;
                    s_i64_1 = l24;
                    s_i64_2 = l25;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i64_ret_i32(vm, 11usize, s_i32_0, s_i64_1, s_i64_2, host);
                    vm.exit_call();
                    let __t8 = __call_res?;
                    s_i32_0 = __t8;
                    l27 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t9 = __call_res?;
                    s_i32_0 = __t9;
                    l28 = s_i32_0;
                    s_i32_0 = l28;
                    s_i32_1 = l26;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l28;
                    s_i32_1 = l27;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l28;
                } else {
                    s_i32_0 = 0i32;
                    l29 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t10 = __call_res?;
                    s_i32_0 = __t10;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                    s_i32_1 = l30;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l30;
                    l31 = s_i32_0;
                    s_i32_0 = 8i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t11 = __call_res?;
                    s_i32_0 = __t11;
                    l32 = s_i32_0;
                    s_i32_0 = l32;
                    s_i32_1 = l29;
                    ops::i32_store8(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l32;
                    s_i32_1 = l31;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            s_i32_0 = l33;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l6;
                    l35 = s_i32_0;
                    s_i32_0 = 1i32;
                    l36 = s_i32_0;
                    s_i32_0 = l34;
                    l37 = s_i32_0;
                    s_i32_0 = l22;
                    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    l38 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t12 = __call_res?;
                    s_i32_0 = __t12;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                    s_i32_1 = l39;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l39;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l39;
                    l40 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l41 = s_i32_0;
                    s_i32_0 = l41;
                    s_i32_1 = l35;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l36;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l37;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l41;
                    s_i64_1 = l38;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l41;
                    s_i32_1 = l40;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l41;
                    l42 = s_i32_0;
                    s_i32_0 = l5;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l42;
                    return Ok(s_i32_0);
                } else {
                    s_i32_0 = l6;
                    l43 = s_i32_0;
                    s_i32_0 = 0i32;
                    l44 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l45 = s_i32_0;
                    s_i32_0 = l45;
                    s_i32_1 = l45;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l45;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l45;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l45;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l45;
                    l46 = s_i32_0;
                    s_i64_0 = l2;
                    l47 = s_i64_0;
                    s_i32_0 = 42i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_0 = __t15;
                    l48 = s_i32_0;
                    s_i32_0 = l48;
                    s_i32_1 = l48;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = 26i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = 26i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i64_1 = 2334106421097295433i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l48;
                    s_i64_1 = 8511913682519814758i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l48;
                    s_i64_1 = 7596573254445526113i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = 99i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l48;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l48;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    l49 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l50 = s_i32_0;
                    s_i32_0 = l50;
                    s_i32_1 = l43;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l50;
                    s_i32_1 = l44;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l50;
                    s_i32_1 = l46;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l50;
                    s_i64_1 = l47;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l50;
                    s_i32_1 = l49;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l50;
                    l51 = s_i32_0;
                    s_i32_0 = l5;
                    vm.deduct_1(host)?;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l51;
                    return Ok(s_i32_0);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = l21;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 2i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l52 = s_i32_0;
                    s_i32_0 = l6;
                    l53 = s_i32_0;
                    s_i32_0 = 0i32;
                    l54 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    l55 = s_i32_0;
                    s_i32_0 = l55;
                    s_i32_1 = l55;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l55;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l55;
                    l56 = s_i32_0;
                    s_i64_0 = l2;
                    l57 = s_i64_0;
                    s_i32_0 = l52;
                    l58 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l59 = s_i32_0;
                    s_i32_0 = l59;
                    s_i32_1 = l53;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l59;
                    s_i32_1 = l54;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l59;
                    s_i32_1 = l56;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l59;
                    s_i64_1 = l57;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l59;
                    s_i32_1 = l58;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l59;
                    l60 = s_i32_0;
                    s_i32_0 = l5;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l60;
                    return Ok(s_i32_0);
                } else {
                }
            }
        }
    }
    s_i32_0 = l6;
    s_i32_1 = l20;
    s_i64_2 = 1114652i64;
    l61 = s_i64_2;
    s_i64_2 = 0i64;
    l62 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
    vm.exit_call();
    let __t20 = __call_res?;
    s_i32_2 = __t20;
    l63 = s_i32_2;
    s_i32_2 = l63;
    s_i64_3 = l61;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l63;
    s_i64_3 = l62;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l63;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i32_0 = __t21;
    l64 = s_i32_0;
    s_i32_0 = l64;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = l64;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_7: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = l6;
            l65 = s_i32_0;
            s_i32_0 = 0i32;
            l66 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_0 = __t22;
            l67 = s_i32_0;
            s_i32_0 = l67;
            s_i32_1 = l67;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l67;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l67;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l67;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l67;
            l68 = s_i32_0;
            s_i64_0 = l2;
            l69 = s_i64_0;
            s_i32_0 = l64;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l70 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            l71 = s_i32_0;
            s_i32_0 = l71;
            s_i32_1 = l65;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l71;
            s_i32_1 = l66;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l71;
            s_i32_1 = l68;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l71;
            s_i64_1 = l69;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l71;
            s_i32_1 = l70;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l71;
            l72 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l72;
            return Ok(s_i32_0);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = l64;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    l73 = s_i32_0;
    s_i32_0 = 0i32;
    l74 = s_i32_0;
    s_i32_0 = l73;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_1 = l20;
            s_i64_2 = 1114388i64;
            l75 = s_i64_2;
            s_i64_2 = 0i64;
            l76 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_2 = __t24;
            l77 = s_i32_2;
            s_i32_2 = l77;
            s_i64_3 = l75;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l77;
            s_i64_3 = l76;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l77;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l78 = s_i32_0;
            s_i32_0 = l78;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = l78;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = l6;
                    l79 = s_i32_0;
                    s_i32_0 = 0i32;
                    l80 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i32_0 = __t26;
                    l81 = s_i32_0;
                    s_i32_0 = l81;
                    s_i32_1 = l81;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l81;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l81;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l81;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l81;
                    l82 = s_i32_0;
                    s_i64_0 = l2;
                    l83 = s_i64_0;
                    s_i32_0 = l78;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l84 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t27 = __call_res?;
                    s_i32_0 = __t27;
                    l85 = s_i32_0;
                    s_i32_0 = l85;
                    s_i32_1 = l79;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l85;
                    s_i32_1 = l80;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l85;
                    s_i32_1 = l82;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l85;
                    s_i64_1 = l83;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l85;
                    s_i32_1 = l84;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l85;
                    l86 = s_i32_0;
                    s_i32_0 = l5;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l86;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l78;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            l73 = s_i32_0;
            s_i32_0 = 1i32;
            l74 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l73;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l87 = s_i32_0;
            s_i32_0 = l1;
            l88 = s_i32_0;
            s_i64_0 = l2;
            l89 = s_i64_0;
            s_i64_0 = l7;
            l90 = s_i64_0;
            s_i32_0 = l74;
            l91 = s_i32_0;
            s_i32_0 = l3;
            l92 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l87;
            s_i32_1 = l88;
            s_i64_2 = l89;
            s_i64_3 = l90;
            s_i32_4 = l91;
            s_i32_5 = l92;
            let __t28 = s_i32_0;
            let __t29 = s_i32_1;
            let __t30 = s_i64_2;
            let __t31 = s_i64_3;
            let __t32 = s_i32_4;
            let __t33 = s_i32_5;
            return DISPATCH.call_direct_p_i32_i32_i64_i64_i32_i32_ret_i32(vm, 0usize, __t28, __t29, __t30, __t31, __t32, __t33, host);
        } else {
        }
    }
    s_i32_0 = l6;
    s_i32_1 = l20;
    s_i64_2 = 1114509i64;
    l93 = s_i64_2;
    s_i64_2 = 0i64;
    l94 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
    vm.exit_call();
    let __t34 = __call_res?;
    s_i32_2 = __t34;
    l95 = s_i32_2;
    s_i32_2 = l95;
    s_i64_3 = l93;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l95;
    s_i64_3 = l94;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l95;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t35 = __call_res?;
    s_i32_0 = __t35;
    l96 = s_i32_0;
    s_i32_0 = l96;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = l96;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l97 = s_i32_0;
            s_i32_0 = 0i32;
            l98 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l99 = s_i32_0;
            s_i32_0 = l99;
            s_i32_1 = l99;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l99;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l99;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l99;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l99;
            l100 = s_i32_0;
            s_i64_0 = l2;
            l101 = s_i64_0;
            s_i32_0 = l96;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l102 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_0 = __t37;
            l103 = s_i32_0;
            s_i32_0 = l103;
            s_i32_1 = l97;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l103;
            s_i32_1 = l98;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l103;
            s_i32_1 = l100;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l103;
            s_i64_1 = l101;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l103;
            s_i32_1 = l102;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l103;
            l104 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l104;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l96;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    l105 = s_i32_0;
    s_i32_0 = l105;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_1 = l20;
            s_i64_2 = 1114673i64;
            l106 = s_i64_2;
            s_i64_2 = 0i64;
            l107 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_2 = __t38;
            l108 = s_i32_2;
            s_i32_2 = l108;
            s_i64_3 = l106;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l108;
            s_i64_3 = l107;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l108;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l109 = s_i32_0;
            s_i32_0 = l109;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = l109;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = l6;
                    l110 = s_i32_0;
                    s_i32_0 = 0i32;
                    l111 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t40 = __call_res?;
                    s_i32_0 = __t40;
                    l112 = s_i32_0;
                    s_i32_0 = l112;
                    s_i32_1 = l112;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l112;
                    l113 = s_i32_0;
                    s_i64_0 = l2;
                    l114 = s_i64_0;
                    s_i32_0 = l109;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l115 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t41 = __call_res?;
                    s_i32_0 = __t41;
                    l116 = s_i32_0;
                    s_i32_0 = l116;
                    s_i32_1 = l110;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l116;
                    vm.deduct_1(host)?;
                    s_i32_1 = l111;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l116;
                    s_i32_1 = l113;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l116;
                    s_i64_1 = l114;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l116;
                    s_i32_1 = l115;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l116;
                    l117 = s_i32_0;
                    s_i32_0 = l5;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l117;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l109;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
            l105 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = l105;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l118 = s_i32_0;
            s_i32_0 = l1;
            l119 = s_i32_0;
            s_i64_0 = l2;
            l120 = s_i64_0;
            s_i64_0 = l7;
            l121 = s_i64_0;
            s_i32_0 = l3;
            l122 = s_i32_0;
            s_i32_0 = l4;
            l123 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l118;
            s_i32_1 = l119;
            s_i64_2 = l120;
            s_i64_3 = l121;
            s_i32_4 = l122;
            s_i32_5 = l123;
            let __t42 = s_i32_0;
            let __t43 = s_i32_1;
            let __t44 = s_i64_2;
            let __t45 = s_i64_3;
            let __t46 = s_i32_4;
            let __t47 = s_i32_5;
            return SubstituteInstance::tail_dispatch_i32(vm, TailStep_i32::Tail(TailTarget_i32::Func440(__t42, __t43, __t44, __t45, __t46, __t47)), host);
        } else {
        }
    }
    s_i32_0 = l6;
    s_i32_1 = l20;
    s_i64_2 = 1114368i64;
    l124 = s_i64_2;
    s_i64_2 = 0i64;
    l125 = s_i64_2;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
    vm.exit_call();
    let __t48 = __call_res?;
    s_i32_2 = __t48;
    l126 = s_i32_2;
    vm.deduct_1(host)?;
    s_i32_2 = l126;
    s_i64_3 = l124;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l126;
    s_i64_3 = l125;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l126;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_i32_ret_i32(vm, 24usize, s_i32_0, s_i32_1, s_i32_2, host);
    vm.exit_call();
    let __t49 = __call_res?;
    s_i32_0 = __t49;
    l127 = s_i32_0;
    s_i32_0 = l127;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = l127;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            l128 = s_i32_0;
            s_i32_0 = 0i32;
            l129 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            l130 = s_i32_0;
            s_i32_0 = l130;
            s_i32_1 = l130;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l130;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l130;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l130;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l130;
            l131 = s_i32_0;
            s_i64_0 = l2;
            l132 = s_i64_0;
            s_i32_0 = l127;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
            l133 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            l134 = s_i32_0;
            s_i32_0 = l134;
            s_i32_1 = l128;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i32_1 = l129;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i32_1 = l131;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l134;
            s_i64_1 = l132;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l134;
            s_i32_1 = l133;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l134;
            l135 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l135;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l127;
    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 5u32)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = l6;
            s_i32_1 = l1;
            s_i64_2 = l7;
            s_i32_3 = l3;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l136 = s_i32_0;
            s_i32_0 = l136;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = l136;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = l136;
                    l137 = s_i32_0;
                    s_i32_0 = l5;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l137;
                    return Ok(s_i32_0);
                } else {
                }
            }
            s_i32_0 = l6;
            l138 = s_i32_0;
            s_i32_0 = 1i32;
            l139 = s_i32_0;
            s_i64_0 = 1114376i64;
            l140 = s_i64_0;
            s_i64_0 = 0i64;
            l141 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t53 = __call_res?;
            s_i32_0 = __t53;
            l142 = s_i32_0;
            s_i32_0 = l142;
            s_i64_1 = l140;
            ops::i64_store(vm, 0, s_i32_0, 0u32, s_i64_1)?;
            s_i32_0 = l142;
            s_i64_1 = l141;
            ops::i64_store(vm, 0, s_i32_0, 8u32, s_i64_1)?;
            s_i32_0 = l142;
            s_i32_1 = l136;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 104usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t54 = __call_res?;
            s_i32_0 = __t54;
            l143 = s_i32_0;
            s_i32_0 = l136;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
            l144 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t55 = __call_res?;
            s_i32_0 = __t55;
            l145 = s_i32_0;
            s_i32_0 = l145;
            s_i32_1 = l145;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l145;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l145;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l145;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l145;
            l146 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t56 = __call_res?;
            s_i32_0 = __t56;
            l147 = s_i32_0;
            s_i32_0 = l147;
            s_i32_1 = l138;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l147;
            s_i32_1 = l139;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l147;
            s_i32_1 = l143;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l147;
            s_i64_1 = l144;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l147;
            s_i32_1 = l146;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l147;
            l148 = s_i32_0;
            s_i32_0 = l5;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l148;
            return Ok(s_i32_0);
        } else {
        }
    }
    s_i32_0 = l6;
    l149 = s_i32_0;
    s_i32_0 = 0i32;
    l150 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t57 = __call_res?;
    s_i32_0 = __t57;
    l151 = s_i32_0;
    s_i32_0 = l151;
    s_i32_1 = l151;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l151;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l151;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l151;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l151;
    l152 = s_i32_0;
    s_i64_0 = l2;
    l153 = s_i64_0;
    s_i32_0 = 59i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t58 = __call_res?;
    s_i32_0 = __t58;
    l154 = s_i32_0;
    s_i32_0 = l154;
    s_i32_1 = l154;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i32_1 = 43i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i32_1 = 43i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i64_1 = 8245933071047814741i64;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l154;
    s_i64_1 = 8461244959899805044i64;
    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
    s_i32_0 = l154;
    s_i64_1 = 8315178114391285861i64;
    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
    s_i32_0 = l154;
    s_i64_1 = 2336920844664531315i64;
    ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
    s_i32_0 = l154;
    s_i64_1 = 7887319652481655620i64;
    ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
    s_i32_0 = l154;
    s_i32_1 = 101i32;
    ops::i32_store8(vm, 0, s_i32_0, 56u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i32_1 = 110i32;
    ops::i32_store8(vm, 0, s_i32_0, 57u32, s_i32_1)?;
    s_i32_0 = l154;
    s_i32_1 = 116i32;
    ops::i32_store8(vm, 0, s_i32_0, 58u32, s_i32_1)?;
    s_i32_0 = l154;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
    vm.exit_call();
    let __t59 = __call_res?;
    s_i32_0 = __t59;
    l155 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t60 = __call_res?;
    s_i32_0 = __t60;
    l156 = s_i32_0;
    s_i32_0 = l156;
    s_i32_1 = l149;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l156;
    s_i32_1 = l150;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l156;
    s_i32_1 = l152;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l156;
    s_i64_1 = l153;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l156;
    s_i32_1 = l155;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l156;
    l157 = s_i32_0;
    s_i32_0 = l5;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l157;
    return Ok(s_i32_0);
    }

    #[inline(never)]
    fn fn_440_step(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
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
    let mut l29: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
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
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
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
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i64_3: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_unit_ret_void(vm, 0usize, host);
    vm.exit_call();
    __call_res?;
    s_i32_0 = vm.get_i32(2usize)?;
    l6 = s_i32_0;
    s_i32_0 = l0;
    l7 = s_i32_0;
    s_i32_0 = l1;
    s_i64_1 = l3;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t0 = __call_res?;
    s_i64_0 = __t0;
    l8 = s_i64_0;
    s_i64_0 = l8;
    s_i32_1 = l1;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l1;
            s_i64_1 = l8;
            s_i64_2 = 1114112i64;
            l9 = s_i64_2;
            s_i64_2 = 0i64;
            l10 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t1 = __call_res?;
            s_i32_2 = __t1;
            l11 = s_i32_2;
            s_i32_2 = l11;
            s_i64_3 = l9;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l11;
            s_i64_3 = l10;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l11;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t2 = __call_res?;
            s_i32_0 = __t2;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t3 = __call_res?;
            s_i32_0 = __t3;
            s_i32_1 = 310i32;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            l12 = s_i32_0;
            s_i32_0 = 0i32;
            l13 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t4 = __call_res?;
            s_i32_0 = __t4;
            l14 = s_i32_0;
            s_i32_0 = l14;
            s_i32_1 = l14;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l14;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l14;
            l15 = s_i32_0;
            s_i64_0 = l2;
            l16 = s_i64_0;
            s_i32_0 = 48i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t5 = __call_res?;
            s_i32_0 = __t5;
            l17 = s_i32_0;
            s_i32_0 = l17;
            s_i32_1 = l17;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = 32i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l17;
            s_i64_1 = 7954891196368708946i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l17;
            s_i64_1 = 8295751938406113652i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l17;
            s_i64_1 = 7599104626777945189i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l17;
            s_i64_1 = 7152877709699540338i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l17;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
            vm.exit_call();
            let __t6 = __call_res?;
            s_i32_1 = __t6;
            l18 = s_i32_1;
            s_i32_1 = l18;
            s_i32_2 = l18;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i64_2 = 7152892884083094304i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l18;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 51i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 49i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 49i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l18;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l18;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t7 = __call_res?;
            s_i32_0 = __t7;
            s_i32_1 = 30i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
            vm.exit_call();
            let __t8 = __call_res?;
            s_i32_1 = __t8;
            l19 = s_i32_1;
            s_i32_1 = l19;
            s_i32_2 = l19;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 14i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 14i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i64_2 = 8007502892198620251i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l19;
            s_i32_2 = 112i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 101i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 114i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 97i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 110i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l19;
            s_i32_2 = 100i32;
            ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
            s_i32_1 = l19;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t9 = __call_res?;
            s_i32_0 = __t9;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
            vm.exit_call();
            let __t10 = __call_res?;
            s_i32_0 = __t10;
            l20 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t11 = __call_res?;
            s_i32_0 = __t11;
            l21 = s_i32_0;
            s_i32_0 = l21;
            s_i32_1 = l12;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = l13;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i32_1 = l15;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l21;
            s_i64_1 = l16;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l21;
            s_i32_1 = l20;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l21;
            l22 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l22;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l8;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t12 = __call_res?;
    s_i32_0 = __t12;
    l23 = s_i32_0;
    s_i32_0 = l23;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
    s_i32_1 = 0i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = l23;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l24 = s_i32_0;
            s_i32_0 = l24;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
        } else {
            s_i32_0 = l23;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 1i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = l7;
                    l25 = s_i32_0;
                    s_i32_0 = 0i32;
                    l26 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t13 = __call_res?;
                    s_i32_0 = __t13;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                    s_i32_1 = l27;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l27;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l27;
                    l28 = s_i32_0;
                    s_i64_0 = l2;
                    l29 = s_i64_0;
                    s_i32_0 = 44i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t14 = __call_res?;
                    s_i32_0 = __t14;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                    s_i32_1 = l30;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 28i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i64_1 = 7308623593077498189i64;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l30;
                    vm.deduct_1(host)?;
                    s_i64_1 = 6734134239452405860i64;
                    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                    s_i32_0 = l30;
                    s_i64_1 = 8246202458560162080i64;
                    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 115i32;
                    ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 110i32;
                    ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                    s_i32_0 = l30;
                    s_i32_1 = 26i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
                    vm.exit_call();
                    let __t15 = __call_res?;
                    s_i32_1 = __t15;
                    l31 = s_i32_1;
                    s_i32_1 = l31;
                    s_i32_2 = l31;
                    s_i32_3 = 16i32;
                    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                    s_i32_1 = l31;
                    s_i32_2 = 10i32;
                    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                    s_i32_1 = l31;
                    s_i32_2 = 10i32;
                    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                    s_i32_1 = l31;
                    s_i32_2 = 1i32;
                    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                    s_i32_1 = l31;
                    s_i64_2 = 8295751938406113652i64;
                    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                    s_i32_1 = l31;
                    s_i32_2 = 101i32;
                    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                    s_i32_1 = l31;
                    s_i32_2 = 116i32;
                    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                    s_i32_1 = l31;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                    vm.exit_call();
                    let __t16 = __call_res?;
                    s_i32_0 = __t16;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
                    vm.exit_call();
                    let __t17 = __call_res?;
                    s_i32_0 = __t17;
                    l32 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t18 = __call_res?;
                    s_i32_0 = __t18;
                    l33 = s_i32_0;
                    s_i32_0 = l33;
                    s_i32_1 = l25;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l33;
                    s_i32_1 = l26;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l33;
                    s_i32_1 = l28;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l33;
                    s_i64_1 = l29;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l33;
                    s_i32_1 = l32;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l33;
                    l34 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l34;
                    return Ok(TailStep_i32::Done(s_i32_0));
                } else {
                    s_i32_0 = l23;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = l7;
                    l36 = s_i32_0;
                    s_i32_0 = 0i32;
                    l37 = s_i32_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t19 = __call_res?;
                    s_i32_0 = __t19;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                    s_i32_1 = l38;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l38;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l38;
                    l39 = s_i32_0;
                    s_i64_0 = l2;
                    l40 = s_i64_0;
                    s_i32_0 = l35;
                    l41 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t20 = __call_res?;
                    s_i32_0 = __t20;
                    l42 = s_i32_0;
                    s_i32_0 = l42;
                    s_i32_1 = l36;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l37;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i32_1 = l39;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l42;
                    s_i64_1 = l40;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l42;
                    vm.deduct_1(host)?;
                    s_i32_1 = l41;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l42;
                    l43 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l43;
                    return Ok(TailStep_i32::Done(s_i32_0));
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    l44 = s_i64_0;
    s_i64_0 = l44;
    s_i64_1 = 1i64;
    s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
    l45 = s_i64_0;
    s_i32_0 = l1;
    s_i64_1 = l8;
    s_i64_2 = 1i64;
    s_i64_1 = ops::i64_add(s_i64_1, s_i64_2);
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
    vm.exit_call();
    let __t21 = __call_res?;
    s_i64_0 = __t21;
    l46 = s_i64_0;
    s_i64_0 = l46;
    s_i64_1 = l45;
    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = l46;
            s_i64_2 = 1114112i64;
            l47 = s_i64_2;
            s_i64_2 = 0i64;
            l48 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t22 = __call_res?;
            s_i32_2 = __t22;
            l49 = s_i32_2;
            s_i32_2 = l49;
            s_i64_3 = l47;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l49;
            s_i64_3 = l48;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l49;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t23 = __call_res?;
            s_i32_0 = __t23;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t24 = __call_res?;
            s_i32_0 = __t24;
            s_i32_1 = 6i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = l1;
            s_i64_1 = l46;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 21usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t25 = __call_res?;
            s_i32_0 = __t25;
            l50 = s_i32_0;
            s_i32_0 = l50;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_1 = 0i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = l50;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    l51 = s_i32_0;
                    s_i32_0 = l1;
                    s_i32_1 = l51;
                    s_i64_1 = ops::i64_load(vm, 0, s_i32_1, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t26 = __call_res?;
                    s_i64_0 = __t26;
                    l46 = s_i64_0;
                } else {
                    s_i32_0 = l50;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 1i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l7;
                            l52 = s_i32_0;
                            s_i32_0 = 0i32;
                            l53 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t27 = __call_res?;
                            s_i32_0 = __t27;
                            l54 = s_i32_0;
                            s_i32_0 = l54;
                            s_i32_1 = l54;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l54;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l54;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l54;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l54;
                            l55 = s_i32_0;
                            s_i64_0 = l2;
                            l56 = s_i64_0;
                            s_i32_0 = 44i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t28 = __call_res?;
                            s_i32_0 = __t28;
                            l57 = s_i32_0;
                            s_i32_0 = l57;
                            s_i32_1 = l57;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 28i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 28i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i64_1 = 7308623593077498189i64;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l57;
                            s_i64_1 = 7526754601088589924i64;
                            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
                            s_i32_0 = l57;
                            s_i64_1 = 8246202458560162080i64;
                            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_0, 40u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 115i32;
                            ops::i32_store8(vm, 0, s_i32_0, 41u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_0, 42u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 110i32;
                            ops::i32_store8(vm, 0, s_i32_0, 43u32, s_i32_1)?;
                            s_i32_0 = l57;
                            s_i32_1 = 31i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
                            vm.exit_call();
                            let __t29 = __call_res?;
                            s_i32_1 = __t29;
                            l58 = s_i32_1;
                            s_i32_1 = l58;
                            s_i32_2 = l58;
                            s_i32_3 = 16i32;
                            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
                            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 15i32;
                            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 15i32;
                            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 1i32;
                            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i64_2 = 8295751938406113652i64;
                            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 101i32;
                            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 116i32;
                            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 32i32;
                            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 108i32;
                            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 105i32;
                            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 115i32;
                            ops::i32_store8(vm, 0, s_i32_1, 29u32, s_i32_2)?;
                            s_i32_1 = l58;
                            s_i32_2 = 116i32;
                            ops::i32_store8(vm, 0, s_i32_1, 30u32, s_i32_2)?;
                            s_i32_1 = l58;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
                            vm.exit_call();
                            let __t30 = __call_res?;
                            s_i32_0 = __t30;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
                            vm.exit_call();
                            let __t31 = __call_res?;
                            s_i32_0 = __t31;
                            l59 = s_i32_0;
                            s_i32_0 = 28i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t32 = __call_res?;
                            s_i32_0 = __t32;
                            l60 = s_i32_0;
                            s_i32_0 = l60;
                            s_i32_1 = l52;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l60;
                            s_i32_1 = l53;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l60;
                            s_i32_1 = l55;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l60;
                            s_i64_1 = l56;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l60;
                            s_i32_1 = l59;
                            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                            s_i32_0 = l60;
                            l61 = s_i32_0;
                            s_i32_0 = l6;
                            vm.set_i32(2usize, s_i32_0)?;
                            s_i32_0 = l61;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        } else {
                            s_i32_0 = l50;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l62 = s_i32_0;
                            s_i32_0 = l7;
                            l63 = s_i32_0;
                            s_i32_0 = 0i32;
                            l64 = s_i32_0;
                            s_i32_0 = 16i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t33 = __call_res?;
                            s_i32_0 = __t33;
                            l65 = s_i32_0;
                            s_i32_0 = l65;
                            s_i32_1 = l65;
                            s_i32_2 = 16i32;
                            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l65;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l65;
                            s_i32_1 = 0i32;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l65;
                            s_i32_1 = 1i32;
                            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                            s_i32_0 = l65;
                            l66 = s_i32_0;
                            s_i64_0 = l2;
                            l67 = s_i64_0;
                            s_i32_0 = l62;
                            l68 = s_i32_0;
                            s_i32_0 = 28i32;
                            vm.enter_call()?;
                            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                            vm.exit_call();
                            let __t34 = __call_res?;
                            s_i32_0 = __t34;
                            l69 = s_i32_0;
                            s_i32_0 = l69;
                            s_i32_1 = l63;
                            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                            s_i32_0 = l69;
                            s_i32_1 = l64;
                            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                            s_i32_0 = l69;
                            s_i32_1 = l66;
                            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                            s_i32_0 = l69;
                            s_i64_1 = l67;
                            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                            s_i32_0 = l69;
                            s_i32_1 = l68;
                            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                            s_i32_0 = l69;
                            l70 = s_i32_0;
                            s_i32_0 = l6;
                            vm.set_i32(2usize, s_i32_0)?;
                            s_i32_0 = l70;
                            return Ok(TailStep_i32::Done(s_i32_0));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        } else {
        }
    }
    s_i64_0 = l46;
    s_i64_1 = l45;
    s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            l71 = s_i32_0;
            s_i32_0 = 0i32;
            l72 = s_i32_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t35 = __call_res?;
            s_i32_0 = __t35;
            vm.deduct_1(host)?;
            l73 = s_i32_0;
            s_i32_0 = l73;
            s_i32_1 = l73;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l73;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l73;
            l74 = s_i32_0;
            s_i64_0 = l2;
            l75 = s_i64_0;
            s_i32_0 = 52i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t36 = __call_res?;
            s_i32_0 = __t36;
            l76 = s_i32_0;
            s_i32_0 = l76;
            s_i32_1 = l76;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 36i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i64_1 = 2334956331002456397i64;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l76;
            s_i64_1 = 2338615488418245733i64;
            ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
            s_i32_0 = l76;
            s_i64_1 = 7575157263497262171i64;
            ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
            s_i32_0 = l76;
            s_i64_1 = 8315178114073370734i64;
            ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
            s_i32_0 = l76;
            s_i32_1 = 101i32;
            ops::i32_store8(vm, 0, s_i32_0, 48u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 110i32;
            ops::i32_store8(vm, 0, s_i32_0, 49u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 116i32;
            ops::i32_store8(vm, 0, s_i32_0, 50u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 97i32;
            ops::i32_store8(vm, 0, s_i32_0, 51u32, s_i32_1)?;
            s_i32_0 = l76;
            s_i32_1 = 29i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
            vm.exit_call();
            let __t37 = __call_res?;
            s_i32_1 = __t37;
            l77 = s_i32_1;
            s_i32_1 = l77;
            s_i32_2 = l77;
            s_i32_3 = 16i32;
            s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
            ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 13i32;
            ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 1i32;
            ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i64_2 = 8387236464176359796i64;
            ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
            s_i32_1 = l77;
            s_i32_2 = 32i32;
            ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 108i32;
            ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 105i32;
            ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 115i32;
            ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
            s_i32_1 = l77;
            s_i32_2 = 116i32;
            ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
            s_i32_1 = l77;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
            vm.exit_call();
            let __t38 = __call_res?;
            s_i32_0 = __t38;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
            vm.exit_call();
            let __t39 = __call_res?;
            s_i32_0 = __t39;
            l78 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t40 = __call_res?;
            s_i32_0 = __t40;
            l79 = s_i32_0;
            s_i32_0 = l79;
            s_i32_1 = l71;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l79;
            s_i32_1 = l72;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l79;
            s_i32_1 = l74;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l79;
            s_i64_1 = l75;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l79;
            s_i32_1 = l78;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l79;
            l80 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l80;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l1;
    s_i64_1 = l46;
    s_i64_2 = 1114112i64;
    l81 = s_i64_2;
    s_i64_2 = 0i64;
    l82 = s_i64_2;
    vm.deduct_1(host)?;
    s_i32_2 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
    vm.exit_call();
    let __t41 = __call_res?;
    s_i32_2 = __t41;
    l83 = s_i32_2;
    s_i32_2 = l83;
    s_i64_3 = l81;
    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
    s_i32_2 = l83;
    s_i64_3 = l82;
    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
    s_i32_2 = l83;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
    vm.exit_call();
    let __t42 = __call_res?;
    s_i32_0 = __t42;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
    vm.exit_call();
    let __t43 = __call_res?;
    s_i32_0 = __t43;
    s_i32_1 = 262i32;
    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
    'blk_10: {
        if s_i32_0 != 0 {
            s_i64_0 = 1i64;
            l84 = s_i64_0;
            s_i64_0 = l46;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l46 = s_i64_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    s_i64_0 = l46;
                    s_i64_1 = l45;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l84;
                            s_i64_1 = 0i64;
                            s_i32_0 = ops::i64_gt_u(s_i64_0, s_i64_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                    if s_i32_0 != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = l1;
                    s_i64_1 = l46;
                    s_i64_2 = 1114112i64;
                    l85 = s_i64_2;
                    s_i64_2 = 0i64;
                    l86 = s_i64_2;
                    s_i32_2 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
                    vm.exit_call();
                    let __t44 = __call_res?;
                    s_i32_2 = __t44;
                    l87 = s_i32_2;
                    s_i32_2 = l87;
                    s_i64_3 = l85;
                    ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
                    s_i32_2 = l87;
                    s_i64_3 = l86;
                    ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
                    s_i32_2 = l87;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
                    vm.exit_call();
                    let __t45 = __call_res?;
                    s_i32_0 = __t45;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
                    vm.exit_call();
                    let __t46 = __call_res?;
                    s_i32_0 = __t46;
                    l88 = s_i32_0;
                    s_i32_0 = l88;
                    s_i32_1 = 255i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i64_0 = l46;
                            s_i64_1 = 2i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l46 = s_i64_0;
                        } else {
                            s_i32_0 = l88;
                            s_i32_1 = 262i32;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = l84;
                                    s_i64_1 = 1i64;
                                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                                    l84 = s_i64_0;
                                } else {
                                    s_i32_0 = l88;
                                    s_i32_1 = 263i32;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = l84;
                                            s_i64_1 = 1i64;
                                            s_i64_0 = ops::i64_sub(s_i64_0, s_i64_1);
                                            l84 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                            s_i64_0 = l46;
                            s_i64_1 = 1i64;
                            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                            l46 = s_i64_0;
                        }
                    }
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
        } else {
            s_i64_0 = l46;
            s_i64_1 = 1i64;
            s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
            l46 = s_i64_0;
        }
    }
    s_i32_0 = 0i32;
    l89 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t47 = __call_res?;
    s_i32_0 = __t47;
    l91 = s_i32_0;
    s_i32_0 = l91;
    s_i32_1 = l91;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l91;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l91;
    l90 = s_i32_0;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            s_i64_0 = l46;
            s_i64_1 = l45;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
            s_i32_0 = ops::i32_eqz(s_i32_0);
            if s_i32_0 != 0 {
                break 'blk_17;
            }
            s_i32_0 = l1;
            s_i64_1 = l46;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i64(vm, 2usize, s_i32_0, s_i64_1, host);
            vm.exit_call();
            let __t48 = __call_res?;
            s_i64_0 = __t48;
            l46 = s_i64_0;
            s_i64_0 = l46;
            s_i64_1 = l45;
            s_i32_0 = ops::i64_ge_u(s_i64_0, s_i64_1);
            'blk_19: {
                if s_i32_0 != 0 {
                    break 'blk_17;
                } else {
                }
            }
            s_i32_0 = l1;
            s_i64_1 = l46;
            s_i64_2 = 1114112i64;
            l92 = s_i64_2;
            s_i64_2 = 0i64;
            l93 = s_i64_2;
            s_i32_2 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_2, host);
            vm.exit_call();
            let __t49 = __call_res?;
            s_i32_2 = __t49;
            l94 = s_i32_2;
            s_i32_2 = l94;
            s_i64_3 = l92;
            ops::i64_store(vm, 0, s_i32_2, 0u32, s_i64_3)?;
            s_i32_2 = l94;
            s_i64_3 = l93;
            ops::i64_store(vm, 0, s_i32_2, 8u32, s_i64_3)?;
            s_i32_2 = l94;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i64_i32_ret_i32(vm, 0usize, s_i32_0, s_i64_1, s_i32_2, host);
            vm.exit_call();
            let __t50 = __call_res?;
            s_i32_0 = __t50;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 64usize, s_i32_0, host);
            vm.exit_call();
            let __t51 = __call_res?;
            s_i32_0 = __t51;
            s_i32_1 = 312i32;
            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i64_0 = l46;
                    s_i64_1 = 1i64;
                    s_i64_0 = ops::i64_add(s_i64_0, s_i64_1);
                    l46 = s_i64_0;
                    continue 'blk_18;
                } else {
                }
            }
            s_i32_0 = l7;
            s_i32_1 = l1;
            s_i64_2 = l46;
            s_i32_3 = l4;
            s_i32_4 = l5;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_i32_i64_i32_i32_ret_i32(vm, 1usize, s_i32_0, s_i32_1, s_i64_2, s_i32_3, s_i32_4, host);
            vm.exit_call();
            let __t52 = __call_res?;
            s_i32_0 = __t52;
            l95 = s_i32_0;
            s_i32_0 = l95;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = l95;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = l95;
                    l96 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l96;
                    return Ok(TailStep_i32::Done(s_i32_0));
                } else {
                }
            }
            s_i32_0 = l95;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 16u32)?;
            l46 = s_i64_0;
            s_i32_0 = l5;
            'blk_22: {
                if s_i32_0 != 0 {
                    s_i32_0 = l95;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    s_i64_1 = 0i64;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_i64_ret_i32(vm, 13usize, s_i32_0, s_i64_1, host);
                    vm.exit_call();
                    let __t53 = __call_res?;
                    s_i32_0 = __t53;
                    l97 = s_i32_0;
                    s_i32_0 = l97;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    s_i32_1 = 0i32;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                    'blk_23: {
                        if s_i32_0 != 0 {
                            s_i32_0 = l97;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l98 = s_i32_0;
                            s_i32_0 = l98;
                            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                            s_i32_1 = l95;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            s_i64_1 = ops::i64_extend_i32_u(s_i32_1);
                            s_i32_0 = ops::i64_eq(s_i64_0, s_i64_1);
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = l7;
                                    l99 = s_i32_0;
                                    s_i32_0 = 1i32;
                                    l100 = s_i32_0;
                                    s_i32_0 = l95;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                                    l101 = s_i32_0;
                                    s_i64_0 = l44;
                                    l102 = s_i64_0;
                                    s_i32_0 = 16i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t54 = __call_res?;
                                    s_i32_0 = __t54;
                                    l103 = s_i32_0;
                                    s_i32_0 = l103;
                                    s_i32_1 = l103;
                                    s_i32_2 = 16i32;
                                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l103;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l103;
                                    s_i32_1 = 0i32;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l103;
                                    s_i32_1 = 1i32;
                                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                                    s_i32_0 = l103;
                                    l104 = s_i32_0;
                                    s_i32_0 = 28i32;
                                    vm.enter_call()?;
                                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                                    vm.exit_call();
                                    let __t55 = __call_res?;
                                    s_i32_0 = __t55;
                                    l105 = s_i32_0;
                                    s_i32_0 = l105;
                                    s_i32_1 = l99;
                                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = l100;
                                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = l101;
                                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    s_i64_1 = l102;
                                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                                    s_i32_0 = l105;
                                    s_i32_1 = l104;
                                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                                    s_i32_0 = l105;
                                    l106 = s_i32_0;
                                    s_i32_0 = l6;
                                    vm.set_i32(2usize, s_i32_0)?;
                                    s_i32_0 = l106;
                                    return Ok(TailStep_i32::Done(s_i32_0));
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = l97;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                            l107 = s_i32_0;
                        }
                    }
                } else {
                    s_i32_0 = l7;
                    l108 = s_i32_0;
                    s_i32_0 = 1i32;
                    l109 = s_i32_0;
                    s_i32_0 = l95;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l110 = s_i32_0;
                    s_i64_0 = l44;
                    l111 = s_i64_0;
                    s_i32_0 = 16i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t56 = __call_res?;
                    s_i32_0 = __t56;
                    l112 = s_i32_0;
                    s_i32_0 = l112;
                    s_i32_1 = l112;
                    s_i32_2 = 16i32;
                    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 0i32;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l112;
                    s_i32_1 = 1i32;
                    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
                    s_i32_0 = l112;
                    l113 = s_i32_0;
                    s_i32_0 = 28i32;
                    vm.enter_call()?;
                    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
                    vm.exit_call();
                    let __t57 = __call_res?;
                    s_i32_0 = __t57;
                    l114 = s_i32_0;
                    s_i32_0 = l114;
                    s_i32_1 = l108;
                    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
                    s_i32_0 = l114;
                    s_i32_1 = l109;
                    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
                    s_i32_0 = l114;
                    s_i32_1 = l110;
                    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
                    s_i32_0 = l114;
                    s_i64_1 = l111;
                    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
                    s_i32_0 = l114;
                    s_i32_1 = l113;
                    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
                    s_i32_0 = l114;
                    l115 = s_i32_0;
                    s_i32_0 = l6;
                    vm.set_i32(2usize, s_i32_0)?;
                    s_i32_0 = l115;
                    return Ok(TailStep_i32::Done(s_i32_0));
                }
            }
            s_i32_0 = l89;
            s_i32_0 = ops::i32_eqz(s_i32_0);
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                    l89 = s_i32_0;
                    s_i32_0 = l95;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 8u32)?;
                    l90 = s_i32_0;
                } else {
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = l5;
    s_i32_0 = ops::i32_eqz(s_i32_0);
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = l89;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = l7;
            l116 = s_i32_0;
            s_i32_0 = 1i32;
            l117 = s_i32_0;
            s_i32_0 = l90;
            l118 = s_i32_0;
            s_i64_0 = l44;
            l119 = s_i64_0;
            s_i32_0 = 16i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t58 = __call_res?;
            s_i32_0 = __t58;
            l120 = s_i32_0;
            s_i32_0 = l120;
            s_i32_1 = l120;
            s_i32_2 = 16i32;
            s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l120;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l120;
            s_i32_1 = 0i32;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l120;
            s_i32_1 = 1i32;
            ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
            s_i32_0 = l120;
            l121 = s_i32_0;
            s_i32_0 = 28i32;
            vm.enter_call()?;
            let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
            vm.exit_call();
            let __t59 = __call_res?;
            s_i32_0 = __t59;
            l122 = s_i32_0;
            s_i32_0 = l122;
            s_i32_1 = l116;
            ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
            s_i32_0 = l122;
            s_i32_1 = l117;
            ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
            s_i32_0 = l122;
            s_i32_1 = l118;
            ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
            s_i32_0 = l122;
            s_i64_1 = l119;
            ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
            s_i32_0 = l122;
            s_i32_1 = l121;
            ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
            s_i32_0 = l122;
            l123 = s_i32_0;
            s_i32_0 = l6;
            vm.set_i32(2usize, s_i32_0)?;
            s_i32_0 = l123;
            return Ok(TailStep_i32::Done(s_i32_0));
        } else {
        }
    }
    s_i32_0 = l7;
    l124 = s_i32_0;
    s_i32_0 = 0i32;
    l125 = s_i32_0;
    s_i32_0 = 16i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t60 = __call_res?;
    s_i32_0 = __t60;
    l126 = s_i32_0;
    s_i32_0 = l126;
    s_i32_1 = l126;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l126;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l126;
    s_i32_1 = 0i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l126;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l126;
    l127 = s_i32_0;
    s_i64_0 = l2;
    l128 = s_i64_0;
    s_i32_0 = 60i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t61 = __call_res?;
    s_i32_0 = __t61;
    l129 = s_i32_0;
    s_i32_0 = l129;
    s_i32_1 = l129;
    s_i32_2 = 16i32;
    s_i32_1 = ops::i32_add(s_i32_1, s_i32_2);
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 44i32;
    ops::i32_store(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 44i32;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 1i32;
    ops::i32_store(vm, 0, s_i32_0, 12u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i64_1 = 7521983764430352206i64;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l129;
    s_i64_1 = 8246202458559704681i64;
    ops::i64_store(vm, 0, s_i32_0, 24u32, s_i64_1)?;
    s_i32_0 = l129;
    s_i64_1 = 7598805623977112421i64;
    ops::i64_store(vm, 0, s_i32_0, 32u32, s_i64_1)?;
    s_i32_0 = l129;
    s_i64_1 = 7236850772546186863i64;
    ops::i64_store(vm, 0, s_i32_0, 40u32, s_i64_1)?;
    s_i32_0 = l129;
    s_i64_1 = 3684053639442098464i64;
    ops::i64_store(vm, 0, s_i32_0, 48u32, s_i64_1)?;
    s_i32_0 = l129;
    s_i32_1 = 57i32;
    ops::i32_store8(vm, 0, s_i32_0, 56u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 55i32;
    ops::i32_store8(vm, 0, s_i32_0, 57u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 32i32;
    ops::i32_store8(vm, 0, s_i32_0, 58u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 111i32;
    ops::i32_store8(vm, 0, s_i32_0, 59u32, s_i32_1)?;
    s_i32_0 = l129;
    s_i32_1 = 29i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_1, host);
    vm.exit_call();
    let __t62 = __call_res?;
    s_i32_1 = __t62;
    l130 = s_i32_1;
    s_i32_1 = l130;
    s_i32_2 = l130;
    s_i32_3 = 16i32;
    s_i32_2 = ops::i32_add(s_i32_2, s_i32_3);
    ops::i32_store(vm, 0, s_i32_1, 0u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 13i32;
    ops::i32_store(vm, 0, s_i32_1, 4u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 13i32;
    ops::i32_store(vm, 0, s_i32_1, 8u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 1i32;
    ops::i32_store(vm, 0, s_i32_1, 12u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i64_2 = 3546080169821479026i64;
    ops::i64_store(vm, 0, s_i32_1, 16u32, s_i64_2)?;
    s_i32_1 = l130;
    s_i32_2 = 32i32;
    ops::i32_store8(vm, 0, s_i32_1, 24u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 108i32;
    ops::i32_store8(vm, 0, s_i32_1, 25u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 105i32;
    ops::i32_store8(vm, 0, s_i32_1, 26u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 115i32;
    ops::i32_store8(vm, 0, s_i32_1, 27u32, s_i32_2)?;
    s_i32_1 = l130;
    s_i32_2 = 116i32;
    ops::i32_store8(vm, 0, s_i32_1, 28u32, s_i32_2)?;
    s_i32_1 = l130;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_i32_ret_i32(vm, 170usize, s_i32_0, s_i32_1, host);
    vm.exit_call();
    let __t63 = __call_res?;
    s_i32_0 = __t63;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 120usize, s_i32_0, host);
    vm.exit_call();
    let __t64 = __call_res?;
    s_i32_0 = __t64;
    l131 = s_i32_0;
    s_i32_0 = 28i32;
    vm.enter_call()?;
    let __call_res = DISPATCH.call_direct_p_i32_ret_i32(vm, 170usize, s_i32_0, host);
    vm.exit_call();
    let __t65 = __call_res?;
    s_i32_0 = __t65;
    l132 = s_i32_0;
    s_i32_0 = l132;
    s_i32_1 = l124;
    ops::i32_store(vm, 0, s_i32_0, 0u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i32_1 = l125;
    ops::i32_store8(vm, 0, s_i32_0, 4u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i32_1 = l127;
    ops::i32_store(vm, 0, s_i32_0, 8u32, s_i32_1)?;
    s_i32_0 = l132;
    s_i64_1 = l128;
    ops::i64_store(vm, 0, s_i32_0, 16u32, s_i64_1)?;
    s_i32_0 = l132;
    s_i32_1 = l131;
    ops::i32_store(vm, 0, s_i32_0, 24u32, s_i32_1)?;
    s_i32_0 = l132;
    l133 = s_i32_0;
    s_i32_0 = l6;
    vm.set_i32(2usize, s_i32_0)?;
    s_i32_0 = l133;
    return Ok(TailStep_i32::Done(s_i32_0));
    }

    fn fn_440(vm: &mut SubstituteVm, p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = SubstituteInstance::fn_440_step(vm, p0, p1, p2, p3, p4, p5, host)?;
        SubstituteInstance::tail_dispatch_i32(vm, step, host)
    }

}

impl WasmSubstituteInstance for SubstituteInstance {
    fn meta(&self) -> SubstituteModuleMeta {
        MODULE_META
    }

    fn vm(&self) -> &SubstituteVm {
        &self.vm
    }

    fn vm_mut(&mut self) -> &mut SubstituteVm {
        &mut self.vm
    }

    fn exported_memory_index(&self) -> Option<usize> {
        Some(0usize)
    }

    fn exported_global_i32(&self, name: &str) -> Option<i32> {
        match name {
            "__shadow_base" => self.vm.globals_i32.get(0usize).copied(),
            "__shadow_limit" => self.vm.globals_i32.get(1usize).copied(),
            "__shadow_sp" => self.vm.globals_i32.get(2usize).copied(),
            "__sl_inited" => self.vm.globals_i32.get(3usize).copied(),
            "__c_0" => self.vm.globals_i32.get(4usize).copied(),
            "__c_1" => self.vm.globals_i32.get(5usize).copied(),
            "__c_2" => self.vm.globals_i32.get(6usize).copied(),
            "__c_3" => self.vm.globals_i32.get(7usize).copied(),
            "__c_4" => self.vm.globals_i32.get(8usize).copied(),
            "__c_5" => self.vm.globals_i32.get(9usize).copied(),
            "__c_6" => self.vm.globals_i32.get(10usize).copied(),
            "__c_7" => self.vm.globals_i32.get(11usize).copied(),
            "__c_8" => self.vm.globals_i32.get(12usize).copied(),
            "__c_9" => self.vm.globals_i32.get(13usize).copied(),
            "__c_10" => self.vm.globals_i32.get(14usize).copied(),
            "__c_11" => self.vm.globals_i32.get(15usize).copied(),
            "__c_12" => self.vm.globals_i32.get(16usize).copied(),
            "__c_13" => self.vm.globals_i32.get(17usize).copied(),
            "__c_14" => self.vm.globals_i32.get(18usize).copied(),
            "__c_15" => self.vm.globals_i32.get(19usize).copied(),
            "__c_16" => self.vm.globals_i32.get(20usize).copied(),
            "__c_17" => self.vm.globals_i32.get(21usize).copied(),
            "__c_18" => self.vm.globals_i32.get(22usize).copied(),
            "__c_19" => self.vm.globals_i32.get(23usize).copied(),
            "__c_20" => self.vm.globals_i32.get(24usize).copied(),
            "__c_21" => self.vm.globals_i32.get(25usize).copied(),
            "__c_22" => self.vm.globals_i32.get(26usize).copied(),
            "__c_23" => self.vm.globals_i32.get(27usize).copied(),
            "__c_24" => self.vm.globals_i32.get(28usize).copied(),
            "__c_25" => self.vm.globals_i32.get(29usize).copied(),
            "__c_26" => self.vm.globals_i32.get(30usize).copied(),
            "__c_27" => self.vm.globals_i32.get(31usize).copied(),
            "__c_28" => self.vm.globals_i32.get(32usize).copied(),
            "__c_29" => self.vm.globals_i32.get(33usize).copied(),
            "__c_30" => self.vm.globals_i32.get(34usize).copied(),
            "__c_31" => self.vm.globals_i32.get(35usize).copied(),
            "__c_32" => self.vm.globals_i32.get(36usize).copied(),
            "__c_33" => self.vm.globals_i32.get(37usize).copied(),
            "__c_34" => self.vm.globals_i32.get(38usize).copied(),
            "__c_35" => self.vm.globals_i32.get(39usize).copied(),
            "__heap_ptr" => Some(self.vm.heap_ptr),
            _ => None,
        }
    }

    fn exported_global_i64(&self, name: &str) -> Option<i64> {
        match name {
            _ => None,
        }
    }

    fn set_heap_ptr(&mut self, val: i32) -> bool {
        self.vm.heap_ptr = val;
        true
    }

    fn call_start(&mut self, _host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        Ok(())
    }

    fn call_entry(&mut self, in_ptr: i32, in_len: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let _ = (in_ptr, in_len);
        let vm = &mut self.vm;
        vm.enter_call()?;
        vm.begin_fast_epoch();
        let res = DISPATCH.call_direct_p_unit_ret_i32(vm, 2usize, host);
        vm.end_fast_epoch();
        vm.exit_call();
        res
    }
}

#[must_use]
pub fn descriptor() -> WasmSubstituteDescriptor {
    WasmSubstituteDescriptor {
        meta: MODULE_META,
        instantiate: instantiate_substitute,
    }
}
}

