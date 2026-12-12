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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_8`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_98a73c65b3ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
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
    let mut l115: i64 = 0i64;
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
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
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
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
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
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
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
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i64 = 0i64;
    let mut l212: i64 = 0i64;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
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
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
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
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l11 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 8i64, host)?;
    l12 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, s_i32_1, host)?;
    l13 = 0i64;
    l14 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            l15 = l13;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l15, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l11, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    l20 = 0i64;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = l26;
                } else {
                    l27 = 0i64;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            l13 = ops::i64_add(l13, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l30, host)?;
            l31 = s_i32_0;
            l32 = 1114697i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_6;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l34, 1i32, l31, 0i32, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l39 = l14;
                    l40 = 0i32;
                    l41 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 12u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l39)?;
                    ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                    ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l47 = s_i32_0;
            l48 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l48, l47) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l46, ops::i32_mul(l48, 4i32)), 0u32)?;
                    l49 = s_i32_0;
                    'blk_9: {
                        s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l50 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l10, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l51 = l14;
                                l52 = 1i32;
                                l53 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l54 = s_i32_0;
                                ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                                ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                                l55 = l54;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l56 = s_i32_0;
                                ops::i32_store(vm, 0, l56, 0u32, l51)?;
                                ops::i32_store8(vm, 0, l56, 4u32, l52)?;
                                ops::i32_store8(vm, 0, l56, 5u32, l53)?;
                                ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                l57 = l56;
                                return Ok(l57);
                            } else {
                            }
                        }
                        l58 = 0i32;
                        l59 = 0i64;
                        'blk_11: {
                            'blk_12: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_11;
                                }
                                l60 = l59;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_13: {
                                    if ops::i64_lt_u(l60, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l61 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l60, host)?;
                                        l62 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l63 = s_i32_0;
                                        ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                                        ops::i32_store(vm, 0, l63, 4u32, l62)?;
                                        s_i32_0 = l63;
                                    } else {
                                        l64 = 0i32;
                                        l65 = 0i64;
                                        l66 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l67 = s_i32_0;
                                        ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                        ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                        l68 = l67;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l69 = s_i32_0;
                                        ops::i32_store8(vm, 0, l69, 0u32, l64)?;
                                        ops::i32_store(vm, 0, l69, 4u32, l68)?;
                                        s_i32_0 = l69;
                                    }
                                }
                                l70 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
                                'blk_14: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
                                        l71 = s_i32_0;
                                        s_i32_0 = l71;
                                    } else {
                                        break 'blk_11;
                                    }
                                }
                                l72 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l72, l50, host)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        l58 = 1i32;
                                        break 'blk_11;
                                    } else {
                                    }
                                }
                                l59 = ops::i64_add(l59, 1i64);
                                continue 'blk_12;
                                break 'blk_12;
                            }
                        }
                        'blk_16: {
                            if ops::i32_eqz(l58) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l50, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l50, host)?;
                            } else {
                            }
                        }
                    }
                    l48 = ops::i32_add(l48, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l73 = 1114697i64;
            l74 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l75 = s_i32_2;
            ops::i64_store(vm, 0, l75, 0u32, l73)?;
            ops::i64_store(vm, 0, l75, 8u32, l74)?;
            l76 = 1114112i64;
            l77 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_4;
            ops::i64_store(vm, 0, l78, 0u32, l76)?;
            ops::i64_store(vm, 0, l78, 8u32, l77)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l75, 0i32, l78, 1i32, l31, host)?;
            l79 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
            'blk_17: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l80 = l14;
                    l81 = 0i32;
                    l82 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l84, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l84, 5u32, l82)?;
                    ops::i32_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    return Ok(l85);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
            l88 = s_i32_0;
            l89 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l89, l88) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                    l90 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        l91 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l91, l10, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l92 = l14;
                                l93 = 1i32;
                                l94 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l95 = s_i32_0;
                                ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                                ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                                l96 = l95;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l97 = s_i32_0;
                                ops::i32_store(vm, 0, l97, 0u32, l92)?;
                                ops::i32_store8(vm, 0, l97, 4u32, l93)?;
                                ops::i32_store8(vm, 0, l97, 5u32, l94)?;
                                ops::i32_store(vm, 0, l97, 8u32, l96)?;
                                l98 = l97;
                                return Ok(l98);
                            } else {
                            }
                        }
                        l99 = 0i32;
                        l100 = 0i64;
                        'blk_22: {
                            'blk_23: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l100, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_22;
                                }
                                l101 = l100;
                                s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                'blk_24: {
                                    if ops::i64_lt_u(l101, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l102 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l101, host)?;
                                        l103 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l104 = s_i32_0;
                                        ops::i32_store8(vm, 0, l104, 0u32, l102)?;
                                        ops::i32_store(vm, 0, l104, 4u32, l103)?;
                                        s_i32_0 = l104;
                                    } else {
                                        l105 = 0i32;
                                        l106 = 0i64;
                                        l107 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l108 = s_i32_0;
                                        ops::i64_store(vm, 0, l108, 0u32, l106)?;
                                        ops::i64_store(vm, 0, l108, 8u32, l107)?;
                                        l109 = l108;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l110 = s_i32_0;
                                        ops::i32_store8(vm, 0, l110, 0u32, l105)?;
                                        ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                        s_i32_0 = l110;
                                    }
                                }
                                l111 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                                'blk_25: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = l112;
                                    } else {
                                        break 'blk_22;
                                    }
                                }
                                l113 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l113, l91, host)?;
                                'blk_26: {
                                    if s_i32_0 != 0 {
                                        l99 = 1i32;
                                        break 'blk_22;
                                    } else {
                                    }
                                }
                                l100 = ops::i64_add(l100, 1i64);
                                continue 'blk_23;
                                break 'blk_23;
                            }
                        }
                        'blk_27: {
                            if ops::i32_eqz(l99) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l91, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l91, host)?;
                            } else {
                            }
                        }
                    }
                    l89 = ops::i32_add(l89, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            l114 = 1114723i64;
            l115 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_2;
            ops::i64_store(vm, 0, l116, 0u32, l114)?;
            ops::i64_store(vm, 0, l116, 8u32, l115)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l14, l31, l116, host)?;
            l117 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
            vm.deduct_1(host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l118 = l14;
                    l119 = 0i32;
                    l120 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, l118)?;
                    ops::i32_store8(vm, 0, l122, 4u32, l119)?;
                    ops::i32_store8(vm, 0, l122, 5u32, l120)?;
                    ops::i32_store(vm, 0, l122, 8u32, l121)?;
                    l123 = l122;
                    return Ok(l123);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
            l125 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
            l126 = s_i32_0;
            l127 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l127, l126) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l125, ops::i32_mul(l127, 4i32)), 0u32)?;
                    l128 = s_i32_0;
                    'blk_31: {
                        s_i32_1 = ops::i32_load(vm, 0, l128, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, s_i32_1, host)?;
                        l129 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 4u32)?;
                        'blk_32: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l130 = l129;
                                return Ok(l130);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l129, 5u32)?;
                        'blk_33: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l128, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                l131 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l131, host)?;
                                'blk_34: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l131, host)?;
                                        l132 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                                        l14 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l133 = l14;
                                                l134 = 0i32;
                                                l135 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                l136 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l137 = s_i32_0;
                                                ops::i32_store(vm, 0, l137, 0u32, l133)?;
                                                ops::i32_store8(vm, 0, l137, 4u32, l134)?;
                                                ops::i32_store8(vm, 0, l137, 5u32, l135)?;
                                                ops::i32_store(vm, 0, l137, 8u32, l136)?;
                                                l138 = l137;
                                                return Ok(l138);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l132, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                        'blk_36: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_37: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l132, 8u32)?;
                                                l139 = 1114112i64;
                                                l140 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l141 = s_i32_2;
                                                ops::i64_store(vm, 0, l141, 0u32, l139)?;
                                                ops::i64_store(vm, 0, l141, 8u32, l140)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l141, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                l142 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l142, l10, host)?;
                                                'blk_38: {
                                                    if s_i32_0 != 0 {
                                                        l143 = l14;
                                                        l144 = 1i32;
                                                        l145 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l146 = s_i32_0;
                                                        ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                                        ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                                        l147 = l146;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                        l148 = s_i32_0;
                                                        ops::i32_store(vm, 0, l148, 0u32, l143)?;
                                                        ops::i32_store8(vm, 0, l148, 4u32, l144)?;
                                                        ops::i32_store8(vm, 0, l148, 5u32, l145)?;
                                                        ops::i32_store(vm, 0, l148, 8u32, l147)?;
                                                        l149 = l148;
                                                        return Ok(l149);
                                                    } else {
                                                    }
                                                }
                                                l150 = 0i32;
                                                l151 = 0i64;
                                                'blk_39: {
                                                    'blk_40: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l151, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_39;
                                                        }
                                                        l152 = l151;
                                                        s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                        'blk_41: {
                                                            if ops::i64_lt_u(l152, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l153 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l152, host)?;
                                                                l154 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l155 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                ops::i32_store(vm, 0, l155, 4u32, l154)?;
                                                                s_i32_0 = l155;
                                                            } else {
                                                                l156 = 0i32;
                                                                l157 = 0i64;
                                                                l158 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l159 = s_i32_0;
                                                                ops::i64_store(vm, 0, l159, 0u32, l157)?;
                                                                ops::i64_store(vm, 0, l159, 8u32, l158)?;
                                                                l160 = l159;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                l161 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l161, 0u32, l156)?;
                                                                ops::i32_store(vm, 0, l161, 4u32, l160)?;
                                                                s_i32_0 = l161;
                                                            }
                                                        }
                                                        l162 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l162, 0u32)?;
                                                        'blk_42: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l162, 4u32)?;
                                                                l163 = s_i32_0;
                                                                s_i32_0 = l163;
                                                            } else {
                                                                break 'blk_39;
                                                            }
                                                        }
                                                        l164 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l164, l142, host)?;
                                                        'blk_43: {
                                                            if s_i32_0 != 0 {
                                                                l150 = 1i32;
                                                                break 'blk_39;
                                                            } else {
                                                            }
                                                        }
                                                        l151 = ops::i64_add(l151, 1i64);
                                                        continue 'blk_40;
                                                        break 'blk_40;
                                                    }
                                                }
                                                'blk_44: {
                                                    if ops::i32_eqz(l150) != 0 {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l142, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l142, host)?;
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
                    l127 = ops::i32_add(l127, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            l165 = l31;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l166 = s_i32_1;
            ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
            ops::i32_store(vm, 0, l166, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l166, 16u32, l165)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l14, l166, host)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
            'blk_45: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l168 = l14;
                    l169 = 0i32;
                    l170 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l167, 12u32)?;
                    l171 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, l168)?;
                    ops::i32_store8(vm, 0, l172, 4u32, l169)?;
                    ops::i32_store8(vm, 0, l172, 5u32, l170)?;
                    ops::i32_store(vm, 0, l172, 8u32, l171)?;
                    l173 = l172;
                    return Ok(l173);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
            l174 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
            l175 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 4u32)?;
            l176 = s_i32_0;
            l177 = 0i32;
            'blk_46: {
                'blk_47: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l177, l176) != 0 {
                        break 'blk_46;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l175, ops::i32_mul(l177, 4i32)), 0u32)?;
                    l178 = s_i32_0;
                    'blk_48: {
                        l179 = 1114722i64;
                        l180 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l181 = s_i32_2;
                        ops::i64_store(vm, 0, l181, 0u32, l179)?;
                        ops::i64_store(vm, 0, l181, 8u32, l180)?;
                        l182 = 1114112i64;
                        l183 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l184 = s_i32_4;
                        ops::i64_store(vm, 0, l184, 0u32, l182)?;
                        ops::i64_store(vm, 0, l184, 8u32, l183)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l178, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l14, 1i32, l181, 0i32, l184, 1i32, s_i32_6, host)?;
                        l185 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
                        l14 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l185, 4u32)?;
                        'blk_49: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l186 = l14;
                                l187 = 0i32;
                                l188 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l185, 12u32)?;
                                l189 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l190 = s_i32_0;
                                ops::i32_store(vm, 0, l190, 0u32, l186)?;
                                ops::i32_store8(vm, 0, l190, 4u32, l187)?;
                                ops::i32_store8(vm, 0, l190, 5u32, l188)?;
                                ops::i32_store(vm, 0, l190, 8u32, l189)?;
                                l191 = l190;
                                return Ok(l191);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l185, 8u32)?;
                        l192 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l192, 0u32)?;
                        l193 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l192, 4u32)?;
                        l194 = s_i32_0;
                        l195 = 0i32;
                        'blk_50: {
                            'blk_51: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l195, l194) != 0 {
                                    break 'blk_50;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l193, ops::i32_mul(l195, 4i32)), 0u32)?;
                                l196 = s_i32_0;
                                'blk_52: {
                                    s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l197 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l197, host)?;
                                    'blk_53: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l197, host)?;
                                            l198 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l198, 0u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l198, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i32, host)?;
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    l199 = l14;
                                                    l200 = 0i32;
                                                    l201 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                    l202 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l203 = s_i32_0;
                                                    ops::i32_store(vm, 0, l203, 0u32, l199)?;
                                                    ops::i32_store8(vm, 0, l203, 4u32, l200)?;
                                                    ops::i32_store8(vm, 0, l203, 5u32, l201)?;
                                                    ops::i32_store(vm, 0, l203, 8u32, l202)?;
                                                    l204 = l203;
                                                    return Ok(l204);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l198, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i32, host)?;
                                            'blk_55: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_56: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                            l205 = 1114112i64;
                                                            l206 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l207 = s_i32_2;
                                                            ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                            ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 0i64, l207, host)?;
                                                            l208 = 1114696i64;
                                                            l209 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l210 = s_i32_1;
                                                            ops::i64_store(vm, 0, l210, 0u32, l208)?;
                                                            ops::i64_store(vm, 0, l210, 8u32, l209)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l210, host)?;
                                                            'blk_57: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                                    l211 = 1114112i64;
                                                                    l212 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l213 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l213, 0u32, l211)?;
                                                                    ops::i64_store(vm, 0, l213, 8u32, l212)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 2i64, l213, host)?;
                                                                    l214 = 1114723i64;
                                                                    l215 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l216 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l216, 0u32, l214)?;
                                                                    ops::i64_store(vm, 0, l216, 8u32, l215)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l216, host)?;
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
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l14, l197, host)?;
                                                    l217 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l217, 0u32)?;
                                                    l14 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l217, 4u32)?;
                                                    'blk_59: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l218 = l217;
                                                            return Ok(l218);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l217, 5u32)?;
                                                    'blk_60: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l198, 8u32)?;
                                                            l219 = 1114112i64;
                                                            l220 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l221 = s_i32_2;
                                                            ops::i64_store(vm, 0, l221, 0u32, l219)?;
                                                            ops::i64_store(vm, 0, l221, 8u32, l220)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 15usize, s_i32_0, 1i64, l221, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                            l222 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l222, l10, host)?;
                                                            'blk_61: {
                                                                if s_i32_0 != 0 {
                                                                    l223 = l14;
                                                                    l224 = 1i32;
                                                                    l225 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l226 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                                                                    ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                                                                    l227 = l226;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l228 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l228, 0u32, l223)?;
                                                                    ops::i32_store8(vm, 0, l228, 4u32, l224)?;
                                                                    ops::i32_store8(vm, 0, l228, 5u32, l225)?;
                                                                    ops::i32_store(vm, 0, l228, 8u32, l227)?;
                                                                    l229 = l228;
                                                                    return Ok(l229);
                                                                } else {
                                                                }
                                                            }
                                                            l230 = 0i32;
                                                            l231 = 0i64;
                                                            'blk_62: {
                                                                'blk_63: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l231, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_62;
                                                                    }
                                                                    l232 = l231;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                                                    'blk_64: {
                                                                        if ops::i64_lt_u(l232, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l233 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l12, l232, host)?;
                                                                            l234 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l235 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l235, 0u32, l233)?;
                                                                            ops::i32_store(vm, 0, l235, 4u32, l234)?;
                                                                            s_i32_0 = l235;
                                                                        } else {
                                                                            l236 = 0i32;
                                                                            l237 = 0i64;
                                                                            l238 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l239 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l239, 0u32, l237)?;
                                                                            ops::i64_store(vm, 0, l239, 8u32, l238)?;
                                                                            l240 = l239;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                            l241 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l241, 0u32, l236)?;
                                                                            ops::i32_store(vm, 0, l241, 4u32, l240)?;
                                                                            s_i32_0 = l241;
                                                                        }
                                                                    }
                                                                    l242 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l242, 0u32)?;
                                                                    'blk_65: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l242, 4u32)?;
                                                                            l243 = s_i32_0;
                                                                            s_i32_0 = l243;
                                                                        } else {
                                                                            break 'blk_62;
                                                                        }
                                                                    }
                                                                    l244 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l244, l222, host)?;
                                                                    'blk_66: {
                                                                        if s_i32_0 != 0 {
                                                                            l230 = 1i32;
                                                                            break 'blk_62;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l231 = ops::i64_add(l231, 1i64);
                                                                    continue 'blk_63;
                                                                    break 'blk_63;
                                                                }
                                                            }
                                                            'blk_67: {
                                                                if ops::i32_eqz(l230) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l12, l222, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l11, l222, host)?;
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
                                l195 = ops::i32_add(l195, 1i32);
                                continue 'blk_51;
                                break 'blk_51;
                            }
                        }
                    }
                    l177 = ops::i32_add(l177, 1i32);
                    continue 'blk_47;
                    break 'blk_47;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l245 = l14;
    l246 = 1i32;
    l247 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l248 = s_i32_0;
    ops::i32_store(vm, 0, l248, 0u32, ops::i32_add(l248, 16i32))?;
    ops::i32_store(vm, 0, l248, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l248, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l248, 12u32, 1i32)?;
    l249 = l248;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l250 = s_i32_0;
    ops::i32_store(vm, 0, l250, 0u32, l245)?;
    ops::i32_store8(vm, 0, l250, 4u32, l246)?;
    ops::i32_store8(vm, 0, l250, 5u32, l247)?;
    ops::i32_store(vm, 0, l250, 8u32, l249)?;
    l251 = l250;
    return Ok(l251);
    }

    #[inline(never)]
    pub fn f_ef0210c05b15(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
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
    let mut l95: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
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
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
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
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l3, host)?;
    l5 = 0i64;
    l6 = l0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l2, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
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
                    s_i32_0 = l18;
                } else {
                    l19 = 0i64;
                    l20 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = l21;
                }
            }
            l22 = s_i32_0;
            l5 = ops::i64_add(l5, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
            l23 = s_i32_0;
            l24 = 1114697i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l29 = s_i32_6;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l26, 1i32, l23, 0i32, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l31 = l6;
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                    l35 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, l31)?;
                    ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                    ops::i32_store(vm, 0, l36, 8u32, l34)?;
                    ops::i32_store(vm, 0, l36, 12u32, l35)?;
                    l37 = l36;
                    return Ok(l37);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l40 = s_i32_0;
            l41 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l41, l40) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                    l42 = s_i32_0;
                    'blk_8: {
                        s_i32_0 = ops::i32_load(vm, 0, l42, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l43 = s_i32_0;
                        l44 = 0i32;
                        l45 = 0i64;
                        'blk_9: {
                            'blk_10: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l45, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_9;
                                }
                                l46 = l45;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l46, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l47 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l46, host)?;
                                        l48 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l49 = s_i32_0;
                                        ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                        ops::i32_store(vm, 0, l49, 4u32, l48)?;
                                        s_i32_0 = l49;
                                    } else {
                                        l50 = 0i32;
                                        l51 = 0i64;
                                        l52 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l53 = s_i32_0;
                                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                                        l54 = l53;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l55 = s_i32_0;
                                        ops::i32_store8(vm, 0, l55, 0u32, l50)?;
                                        ops::i32_store(vm, 0, l55, 4u32, l54)?;
                                        s_i32_0 = l55;
                                    }
                                }
                                l56 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                                        l57 = s_i32_0;
                                        s_i32_0 = l57;
                                    } else {
                                        break 'blk_9;
                                    }
                                }
                                l58 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l43, host)?;
                                'blk_13: {
                                    if s_i32_0 != 0 {
                                        l44 = 1i32;
                                        break 'blk_9;
                                    } else {
                                    }
                                }
                                l45 = ops::i64_add(l45, 1i64);
                                continue 'blk_10;
                                break 'blk_10;
                            }
                        }
                        'blk_14: {
                            if ops::i32_eqz(l44) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l43, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l43, host)?;
                            } else {
                            }
                        }
                    }
                    l41 = ops::i32_add(l41, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l59 = 1114697i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l61 = s_i32_2;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l64 = s_i32_4;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l61, 0i32, l64, 1i32, l23, host)?;
            l65 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 4u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l66 = l6;
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l65, 12u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l66)?;
                    ops::i32_store8(vm, 0, l71, 4u32, l67)?;
                    ops::i32_store(vm, 0, l71, 8u32, l69)?;
                    ops::i32_store(vm, 0, l71, 12u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
            vm.deduct_1(host)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l74 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l75 = s_i32_0;
            l76 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l76, l75) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l74, ops::i32_mul(l76, 4i32)), 0u32)?;
                    l77 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                        l78 = s_i32_0;
                        l79 = 0i32;
                        l80 = 0i64;
                        'blk_19: {
                            'blk_20: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l80, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_19;
                                }
                                l81 = l80;
                                s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                'blk_21: {
                                    if ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l82 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l81, host)?;
                                        l83 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l84 = s_i32_0;
                                        ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                                        ops::i32_store(vm, 0, l84, 4u32, l83)?;
                                        s_i32_0 = l84;
                                    } else {
                                        l85 = 0i32;
                                        l86 = 0i64;
                                        l87 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l88 = s_i32_0;
                                        ops::i64_store(vm, 0, l88, 0u32, l86)?;
                                        ops::i64_store(vm, 0, l88, 8u32, l87)?;
                                        l89 = l88;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l90 = s_i32_0;
                                        ops::i32_store8(vm, 0, l90, 0u32, l85)?;
                                        ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                        s_i32_0 = l90;
                                    }
                                }
                                l91 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l91, 0u32)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                        l92 = s_i32_0;
                                        s_i32_0 = l92;
                                    } else {
                                        break 'blk_19;
                                    }
                                }
                                l93 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l93, l78, host)?;
                                'blk_23: {
                                    if s_i32_0 != 0 {
                                        l79 = 1i32;
                                        break 'blk_19;
                                    } else {
                                    }
                                }
                                l80 = ops::i64_add(l80, 1i64);
                                continue 'blk_20;
                                break 'blk_20;
                            }
                        }
                        'blk_24: {
                            if ops::i32_eqz(l79) != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l78, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l78, host)?;
                            } else {
                            }
                        }
                    }
                    l76 = ops::i32_add(l76, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            l94 = 1114723i64;
            l95 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l96 = s_i32_2;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l6, l23, l96, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l98 = l6;
                    l99 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l100 = s_i32_0;
                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                    ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                    l101 = l100;
                    s_i32_0 = ops::i32_load(vm, 0, l97, 12u32)?;
                    l102 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, l98)?;
                    ops::i32_store8(vm, 0, l103, 4u32, l99)?;
                    ops::i32_store(vm, 0, l103, 8u32, l101)?;
                    ops::i32_store(vm, 0, l103, 12u32, l102)?;
                    l104 = l103;
                    return Ok(l104);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
            l107 = s_i32_0;
            l108 = 0i32;
            'blk_26: {
                'blk_27: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l108, l107) != 0 {
                        break 'blk_26;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
                    l109 = s_i32_0;
                    'blk_28: {
                        s_i32_1 = ops::i32_load(vm, 0, l109, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, s_i32_1, host)?;
                        l110 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l110, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 4u32)?;
                        'blk_29: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l111 = l6;
                                l112 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l113 = s_i32_0;
                                ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                l114 = l113;
                                s_i32_0 = ops::i32_load(vm, 0, l110, 8u32)?;
                                l115 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l116 = s_i32_0;
                                ops::i32_store(vm, 0, l116, 0u32, l111)?;
                                ops::i32_store8(vm, 0, l116, 4u32, l112)?;
                                ops::i32_store(vm, 0, l116, 8u32, l114)?;
                                ops::i32_store(vm, 0, l116, 12u32, l115)?;
                                l117 = l116;
                                return Ok(l117);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l110, 5u32)?;
                        'blk_30: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                l118 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l118, host)?;
                                'blk_31: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l118, host)?;
                                        l119 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                                        l6 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                        'blk_32: {
                                            if s_i32_0 != 0 {
                                                l120 = l6;
                                                l121 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l122 = s_i32_0;
                                                ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                                                ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                                                l123 = l122;
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                l124 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l125 = s_i32_0;
                                                ops::i32_store(vm, 0, l125, 0u32, l120)?;
                                                ops::i32_store8(vm, 0, l125, 4u32, l121)?;
                                                ops::i32_store(vm, 0, l125, 8u32, l123)?;
                                                ops::i32_store(vm, 0, l125, 12u32, l124)?;
                                                l126 = l125;
                                                return Ok(l126);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                l127 = 1114112i64;
                                                l128 = 0i64;
                                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l129 = s_i32_2;
                                                ops::i64_store(vm, 0, l129, 0u32, l127)?;
                                                ops::i64_store(vm, 0, l129, 8u32, l128)?;
                                                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l129, host)?;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                l130 = s_i32_0;
                                                l131 = 0i32;
                                                l132 = 0i64;
                                                'blk_35: {
                                                    'blk_36: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l132, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_35;
                                                        }
                                                        l133 = l132;
                                                        s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                        'blk_37: {
                                                            if ops::i64_lt_u(l133, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l134 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l133, host)?;
                                                                l135 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l136 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l136, 0u32, l134)?;
                                                                ops::i32_store(vm, 0, l136, 4u32, l135)?;
                                                                s_i32_0 = l136;
                                                            } else {
                                                                l137 = 0i32;
                                                                l138 = 0i64;
                                                                l139 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l140 = s_i32_0;
                                                                ops::i64_store(vm, 0, l140, 0u32, l138)?;
                                                                ops::i64_store(vm, 0, l140, 8u32, l139)?;
                                                                l141 = l140;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l142 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l142, 0u32, l137)?;
                                                                ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                                                s_i32_0 = l142;
                                                            }
                                                        }
                                                        l143 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
                                                        'blk_38: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l143, 4u32)?;
                                                                l144 = s_i32_0;
                                                                s_i32_0 = l144;
                                                            } else {
                                                                break 'blk_35;
                                                            }
                                                        }
                                                        l145 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l145, l130, host)?;
                                                        'blk_39: {
                                                            if s_i32_0 != 0 {
                                                                l131 = 1i32;
                                                                break 'blk_35;
                                                            } else {
                                                            }
                                                        }
                                                        l132 = ops::i64_add(l132, 1i64);
                                                        continue 'blk_36;
                                                        break 'blk_36;
                                                    }
                                                }
                                                'blk_40: {
                                                    if ops::i32_eqz(l131) != 0 {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l130, host)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l130, host)?;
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
                    l108 = ops::i32_add(l108, 1i32);
                    continue 'blk_27;
                    break 'blk_27;
                }
            }
            l146 = l23;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l147 = s_i32_1;
            ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
            ops::i32_store(vm, 0, l147, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l147, 16u32, l146)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l6, l147, host)?;
            l148 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l148, 0u32)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l148, 4u32)?;
            'blk_41: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l149 = l6;
                    l150 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l151 = s_i32_0;
                    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                    l152 = l151;
                    s_i32_0 = ops::i32_load(vm, 0, l148, 12u32)?;
                    l153 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, l149)?;
                    ops::i32_store8(vm, 0, l154, 4u32, l150)?;
                    ops::i32_store(vm, 0, l154, 8u32, l152)?;
                    ops::i32_store(vm, 0, l154, 12u32, l153)?;
                    l155 = l154;
                    return Ok(l155);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l148, 8u32)?;
            l156 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l156, 0u32)?;
            l157 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l156, 4u32)?;
            l158 = s_i32_0;
            l159 = 0i32;
            'blk_42: {
                'blk_43: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l159, l158) != 0 {
                        break 'blk_42;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l157, ops::i32_mul(l159, 4i32)), 0u32)?;
                    l160 = s_i32_0;
                    'blk_44: {
                        l161 = 1114722i64;
                        l162 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l163 = s_i32_2;
                        ops::i64_store(vm, 0, l163, 0u32, l161)?;
                        ops::i64_store(vm, 0, l163, 8u32, l162)?;
                        l164 = 1114112i64;
                        l165 = 0i64;
                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l166 = s_i32_4;
                        ops::i64_store(vm, 0, l166, 0u32, l164)?;
                        ops::i64_store(vm, 0, l166, 8u32, l165)?;
                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l160, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, 1i32, l163, 0i32, l166, 1i32, s_i32_6, host)?;
                        l167 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l167, 0u32)?;
                        l6 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l167, 4u32)?;
                        'blk_45: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l168 = l6;
                                l169 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l170 = s_i32_0;
                                ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                                ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                                l171 = l170;
                                s_i32_0 = ops::i32_load(vm, 0, l167, 12u32)?;
                                l172 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l173 = s_i32_0;
                                ops::i32_store(vm, 0, l173, 0u32, l168)?;
                                ops::i32_store8(vm, 0, l173, 4u32, l169)?;
                                ops::i32_store(vm, 0, l173, 8u32, l171)?;
                                ops::i32_store(vm, 0, l173, 12u32, l172)?;
                                l174 = l173;
                                return Ok(l174);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l167, 8u32)?;
                        l175 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                        l176 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                        l177 = s_i32_0;
                        l178 = 0i32;
                        'blk_46: {
                            'blk_47: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l178, l177) != 0 {
                                    break 'blk_46;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                                l179 = s_i32_0;
                                'blk_48: {
                                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                    l180 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l180, host)?;
                                    'blk_49: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l6, l180, host)?;
                                            l181 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
                                            l6 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 2i32, host)?;
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    l182 = l6;
                                                    l183 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                                    l185 = l184;
                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                    l186 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l187 = s_i32_0;
                                                    ops::i32_store(vm, 0, l187, 0u32, l182)?;
                                                    ops::i32_store8(vm, 0, l187, 4u32, l183)?;
                                                    ops::i32_store(vm, 0, l187, 8u32, l185)?;
                                                    ops::i32_store(vm, 0, l187, 12u32, l186)?;
                                                    l188 = l187;
                                                    return Ok(l188);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                                            'blk_51: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                                    'blk_52: {
                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                            l189 = 1114112i64;
                                                            l190 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l191 = s_i32_2;
                                                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, l191, host)?;
                                                            l192 = 1114696i64;
                                                            l193 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l194 = s_i32_1;
                                                            ops::i64_store(vm, 0, l194, 0u32, l192)?;
                                                            ops::i64_store(vm, 0, l194, 8u32, l193)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l194, host)?;
                                                            'blk_53: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                                    l195 = 1114112i64;
                                                                    l196 = 0i64;
                                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l197 = s_i32_2;
                                                                    ops::i64_store(vm, 0, l197, 0u32, l195)?;
                                                                    ops::i64_store(vm, 0, l197, 8u32, l196)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 2i64, l197, host)?;
                                                                    l198 = 1114723i64;
                                                                    l199 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                    l200 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l200, 0u32, l198)?;
                                                                    ops::i64_store(vm, 0, l200, 8u32, l199)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, l200, host)?;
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
                                            'blk_54: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l6, l180, host)?;
                                                    l201 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l201, 0u32)?;
                                                    l6 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 4u32)?;
                                                    'blk_55: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l202 = l6;
                                                            l203 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l204 = s_i32_0;
                                                            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                                            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                                            l205 = l204;
                                                            s_i32_0 = ops::i32_load(vm, 0, l201, 8u32)?;
                                                            l206 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l207 = s_i32_0;
                                                            ops::i32_store(vm, 0, l207, 0u32, l202)?;
                                                            ops::i32_store8(vm, 0, l207, 4u32, l203)?;
                                                            ops::i32_store(vm, 0, l207, 8u32, l205)?;
                                                            ops::i32_store(vm, 0, l207, 12u32, l206)?;
                                                            l208 = l207;
                                                            return Ok(l208);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 5u32)?;
                                                    'blk_56: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                                                            l209 = 1114112i64;
                                                            l210 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l211 = s_i32_2;
                                                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 1i64, l211, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                            l212 = s_i32_0;
                                                            l213 = 0i32;
                                                            l214 = 0i64;
                                                            'blk_57: {
                                                                'blk_58: loop {
                                                                    vm.deduct_1(host)?;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l214, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                        break 'blk_57;
                                                                    }
                                                                    l215 = l214;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                                                    'blk_59: {
                                                                        if ops::i64_lt_u(l215, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            l216 = 1i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l215, host)?;
                                                                            l217 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l218 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l218, 0u32, l216)?;
                                                                            ops::i32_store(vm, 0, l218, 4u32, l217)?;
                                                                            s_i32_0 = l218;
                                                                        } else {
                                                                            l219 = 0i32;
                                                                            l220 = 0i64;
                                                                            l221 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                            l222 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l222, 0u32, l220)?;
                                                                            ops::i64_store(vm, 0, l222, 8u32, l221)?;
                                                                            l223 = l222;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                            l224 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l224, 0u32, l219)?;
                                                                            ops::i32_store(vm, 0, l224, 4u32, l223)?;
                                                                            s_i32_0 = l224;
                                                                        }
                                                                    }
                                                                    l225 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 0u32)?;
                                                                    'blk_60: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l225, 4u32)?;
                                                                            l226 = s_i32_0;
                                                                            s_i32_0 = l226;
                                                                        } else {
                                                                            break 'blk_57;
                                                                        }
                                                                    }
                                                                    l227 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l227, l212, host)?;
                                                                    'blk_61: {
                                                                        if s_i32_0 != 0 {
                                                                            l213 = 1i32;
                                                                            break 'blk_57;
                                                                        } else {
                                                                        }
                                                                    }
                                                                    l214 = ops::i64_add(l214, 1i64);
                                                                    continue 'blk_58;
                                                                    break 'blk_58;
                                                                }
                                                            }
                                                            'blk_62: {
                                                                if ops::i32_eqz(l213) != 0 {
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l212, host)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l212, host)?;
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
                                l178 = ops::i32_add(l178, 1i32);
                                continue 'blk_47;
                                break 'blk_47;
                            }
                        }
                    }
                    l159 = ops::i32_add(l159, 1i32);
                    continue 'blk_43;
                    break 'blk_43;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l228 = l6;
    l229 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l4, host)?;
    l230 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l231 = s_i32_0;
    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
    l232 = l231;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i32_store(vm, 0, l233, 0u32, l228)?;
    ops::i32_store8(vm, 0, l233, 4u32, l229)?;
    ops::i32_store(vm, 0, l233, 8u32, l230)?;
    ops::i32_store(vm, 0, l233, 12u32, l232)?;
    l234 = l233;
    return Ok(l234);
    }

    #[inline(never)]
    pub fn f_4a9140831400_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l1));
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            l2 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    let __t0 = l0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_4a9140831400(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4a9140831400_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0e29d9c9aef6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 2192i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l3, 2221i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2203i32);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l3, 2217i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_eq(l3, 2223i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2224i32);
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            return Ok(l5);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l3, 2230i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l3, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 2200i32);
                }
            }
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_bbddbcb13af0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l4, l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l2, ops::i32_mul(l4, 4i32)), 0u32)?;
            l5 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l5, host)?;
                l6 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_4: {
                    if ops::i32_ne(l6, s_i32_1) != 0 {
                        'blk_5: {
                            if ops::i32_ge_u(l6, 647i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l6, 1928i32);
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
                        l7 = 1i32;
                        return Ok(l7);
                    } else {
                    }
                }
            }
            l4 = ops::i32_add(l4, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 0i32;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_8d15cf5738bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l52 = l3;
    l53 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, l52)?;
    ops::i32_store8(vm, 0, l56, 4u32, l53)?;
    ops::i32_store(vm, 0, l56, 8u32, l55)?;
    l57 = l56;
    return Ok(l57);
    }

    #[inline(never)]
    pub fn f_fca6a0b6ce17(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = l0;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l4)?;
            ops::i32_store8(vm, 0, l11, 4u32, l5)?;
            ops::i32_store8(vm, 0, l11, 5u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l8)?;
            ops::i32_store(vm, 0, l11, 12u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l3, host)?;
    l13 = s_i32_0;
    l14 = l0;
    l15 = 1114723i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 1114683i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    l23 = 1114726i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l27, 16u32, l18)?;
    ops::i32_store(vm, 0, l27, 20u32, l22)?;
    ops::i32_store(vm, 0, l27, 24u32, l26)?;
    l28 = l27;
    l29 = l28;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
    l31 = s_i32_0;
    l32 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l32, l31) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
            l33 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l14, l1, l33, host)?;
                l34 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l35 = l14;
                        l36 = 2i32;
                        l37 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                        l38 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l39 = s_i32_0;
                        ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                        ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                        l40 = l39;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, l35)?;
                        ops::i32_store8(vm, 0, l41, 4u32, l36)?;
                        ops::i32_store8(vm, 0, l41, 5u32, l37)?;
                        ops::i32_store(vm, 0, l41, 8u32, l38)?;
                        ops::i32_store(vm, 0, l41, 12u32, l40)?;
                        l42 = l41;
                        return Ok(l42);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                l43 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                l44 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                l45 = s_i32_0;
                l46 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l46, l45) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l44, ops::i32_mul(l46, 4i32)), 0u32)?;
                        l47 = s_i32_0;
                        'blk_8: {
                            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, s_i32_1, host)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l49 = l14;
                                    l50 = 2i32;
                                    l51 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                                    l52 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l53 = s_i32_0;
                                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                                    l54 = l53;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, l49)?;
                                    ops::i32_store8(vm, 0, l55, 4u32, l50)?;
                                    ops::i32_store8(vm, 0, l55, 5u32, l51)?;
                                    ops::i32_store(vm, 0, l55, 8u32, l52)?;
                                    ops::i32_store(vm, 0, l55, 12u32, l54)?;
                                    l56 = l55;
                                    return Ok(l56);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 5u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l57 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l57, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l14, l57, host)?;
                                            l58 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l59 = l14;
                                                    l60 = 2i32;
                                                    l61 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l58, 12u32)?;
                                                    l62 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l63 = s_i32_0;
                                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                                    l64 = l63;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l65 = s_i32_0;
                                                    ops::i32_store(vm, 0, l65, 0u32, l59)?;
                                                    ops::i32_store8(vm, 0, l65, 4u32, l60)?;
                                                    ops::i32_store8(vm, 0, l65, 5u32, l61)?;
                                                    ops::i32_store(vm, 0, l65, 8u32, l62)?;
                                                    ops::i32_store(vm, 0, l65, 12u32, l64)?;
                                                    l66 = l65;
                                                    return Ok(l66);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                                                    l67 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l67, host)?;
                                                    'blk_14: {
                                                        if s_i32_0 != 0 {
                                                            l68 = l14;
                                                            l69 = 1i32;
                                                            l70 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l71 = s_i32_0;
                                                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                                            l72 = l71;
                                                            l73 = l67;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l74 = s_i32_0;
                                                            ops::i32_store(vm, 0, l74, 0u32, l68)?;
                                                            ops::i32_store8(vm, 0, l74, 4u32, l69)?;
                                                            ops::i32_store8(vm, 0, l74, 5u32, l70)?;
                                                            ops::i32_store(vm, 0, l74, 8u32, l72)?;
                                                            ops::i32_store(vm, 0, l74, 12u32, l73)?;
                                                            l75 = l74;
                                                            return Ok(l75);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l67, host)?;
                                                    l76 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
                                                    'blk_15: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            l77 = l14;
                                                            l78 = 2i32;
                                                            l79 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 46i32, host)?;
                                                            l80 = s_i32_0;
                                                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                                            ops::i32_store(vm, 0, l80, 4u32, 30i32)?;
                                                            ops::i32_store(vm, 0, l80, 8u32, 30i32)?;
                                                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                                            ops::i64_store(vm, 0, l80, 16u32, 7308623593077498189i64)?;
                                                            ops::i64_store(vm, 0, l80, 24u32, 3691035384780955748i64)?;
                                                            ops::i64_store(vm, 0, l80, 32u32, 8079569213543292985i64)?;
                                                            ops::i32_store8(vm, 0, l80, 40u32, 97i32)?;
                                                            ops::i32_store8(vm, 0, l80, 41u32, 121i32)?;
                                                            ops::i32_store8(vm, 0, l80, 42u32, 108i32)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store8(vm, 0, l80, 43u32, 111i32)?;
                                                            ops::i32_store8(vm, 0, l80, 44u32, 97i32)?;
                                                            ops::i32_store8(vm, 0, l80, 45u32, 100i32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l80, host)?;
                                                            l81 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l82 = s_i32_0;
                                                            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                                            ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                                            l83 = l82;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l84 = s_i32_0;
                                                            ops::i32_store(vm, 0, l84, 0u32, l77)?;
                                                            ops::i32_store8(vm, 0, l84, 4u32, l78)?;
                                                            ops::i32_store8(vm, 0, l84, 5u32, l79)?;
                                                            ops::i32_store(vm, 0, l84, 8u32, l81)?;
                                                            ops::i32_store(vm, 0, l84, 12u32, l83)?;
                                                            l85 = l84;
                                                            return Ok(l85);
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, l76, 4u32)?;
                                                    l86 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l86, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l87 = l14;
                                                            l88 = 1i32;
                                                            l89 = 0i32;
                                                            l90 = l86;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l91 = s_i32_0;
                                                            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                                            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                                            l92 = l91;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l93 = s_i32_0;
                                                            ops::i32_store(vm, 0, l93, 0u32, l87)?;
                                                            ops::i32_store8(vm, 0, l93, 4u32, l88)?;
                                                            vm.deduct_1(host)?;
                                                            ops::i32_store8(vm, 0, l93, 5u32, l89)?;
                                                            ops::i32_store(vm, 0, l93, 8u32, l90)?;
                                                            ops::i32_store(vm, 0, l93, 12u32, l92)?;
                                                            l94 = l93;
                                                            return Ok(l94);
                                                        } else {
                                                        }
                                                    }
                                                    l95 = l57;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                    l96 = s_i32_2;
                                                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                                                    ops::i32_store(vm, 0, l96, 4u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l96, 8u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                                                    ops::i32_store(vm, 0, l96, 16u32, l95)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 14usize, l14, l86, l96, host)?;
                                                    l97 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l97, 0u32)?;
                                                    l14 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            vm.deduct_1(host)?;
                                                            l98 = l14;
                                                            l99 = 2i32;
                                                            l100 = 0i32;
                                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                                            l101 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l102 = s_i32_0;
                                                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                                            l103 = l102;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l104 = s_i32_0;
                                                            ops::i32_store(vm, 0, l104, 0u32, l98)?;
                                                            ops::i32_store8(vm, 0, l104, 4u32, l99)?;
                                                            ops::i32_store8(vm, 0, l104, 5u32, l100)?;
                                                            ops::i32_store(vm, 0, l104, 8u32, l101)?;
                                                            ops::i32_store(vm, 0, l104, 12u32, l103)?;
                                                            l105 = l104;
                                                            return Ok(l105);
                                                        } else {
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l97, 8u32)?;
                                                            l106 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l106, host)?;
                                                            'blk_19: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l106, host)?;
                                                                    'blk_20: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l106, host)?;
                                                                            'blk_21: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                                                                                    s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l106, host)?;
                                                                    'blk_23: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l106, host)?;
                                                                        }
                                                                    }
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            l107 = l14;
                                                                            l108 = 1i32;
                                                                            l109 = 0i32;
                                                                            l110 = l106;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l111 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                                                            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                                                            l112 = l111;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l113 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l113, 0u32, l107)?;
                                                                            ops::i32_store8(vm, 0, l113, 4u32, l108)?;
                                                                            ops::i32_store8(vm, 0, l113, 5u32, l109)?;
                                                                            ops::i32_store(vm, 0, l113, 8u32, l110)?;
                                                                            ops::i32_store(vm, 0, l113, 12u32, l112)?;
                                                                            l114 = l113;
                                                                            return Ok(l114);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                                                                    'blk_25: {
                                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                                                                            l115 = 1114112i64;
                                                                            l116 = 0i64;
                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l117 = s_i32_2;
                                                                            ops::i64_store(vm, 0, l117, 0u32, l115)?;
                                                                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l106, 0i64, l117, host)?;
                                                                            l118 = 1114372i64;
                                                                            l119 = 0i64;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l120 = s_i32_1;
                                                                            ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                                                            ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l120, host)?;
                                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_26: {
                                                                        if s_i32_0 != 0 {
                                                                            l121 = 1114112i64;
                                                                            l122 = 0i64;
                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l123 = s_i32_2;
                                                                            ops::i64_store(vm, 0, l123, 0u32, l121)?;
                                                                            ops::i64_store(vm, 0, l123, 8u32, l122)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l106, 0i64, l123, host)?;
                                                                            l124 = s_i32_0;
                                                                            vm.enter_call()?;
                                                                            let __call_res = Self::f_fca6a0b6ce17(vm, dispatch, g_map, c_map, l14, l124, l13, host);
                                                                            vm.exit_call();
                                                                            s_i32_0 = __call_res?;
                                                                            l125 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                                                            l14 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                                                            'blk_27: {
                                                                                if s_i32_0 != 0 {
                                                                                    l126 = l125;
                                                                                    return Ok(l126);
                                                                                } else {
                                                                                }
                                                                            }
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                                                            'blk_28: {
                                                                                if s_i32_0 != 0 {
                                                                                    l127 = l14;
                                                                                    l128 = 1i32;
                                                                                    l129 = 0i32;
                                                                                    l130 = l106;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                    l131 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                                                                    l132 = l131;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                    l133 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l133, 0u32, l127)?;
                                                                                    ops::i32_store8(vm, 0, l133, 4u32, l128)?;
                                                                                    ops::i32_store8(vm, 0, l133, 5u32, l129)?;
                                                                                    ops::i32_store(vm, 0, l133, 8u32, l130)?;
                                                                                    ops::i32_store(vm, 0, l133, 12u32, l132)?;
                                                                                    l134 = l133;
                                                                                    return Ok(l134);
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
                                        } else {
                                            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_fca6a0b6ce17(vm, dispatch, g_map, c_map, l14, s_i32_1, l13, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l135 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
                                            l14 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 2i32, host)?;
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    l136 = l135;
                                                    return Ok(l136);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                                            'blk_30: {
                                                if s_i32_0 != 0 {
                                                    l137 = l135;
                                                    return Ok(l137);
                                                } else {
                                                }
                                            }
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l46 = ops::i32_add(l46, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l32 = ops::i32_add(l32, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l138 = l14;
    l139 = 0i32;
    l140 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    l142 = l141;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
    ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
    l144 = l143;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, l138)?;
    ops::i32_store8(vm, 0, l145, 4u32, l139)?;
    ops::i32_store8(vm, 0, l145, 5u32, l140)?;
    ops::i32_store(vm, 0, l145, 8u32, l142)?;
    ops::i32_store(vm, 0, l145, 12u32, l144)?;
    l146 = l145;
    return Ok(l146);
    }

    #[inline(never)]
    pub fn f_c16f79ef7d64_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_2;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_c16f79ef7d64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c16f79ef7d64_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_45337339ce72(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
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
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1927i32) != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_sub(l3, 1i64), s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l5 = l0;
            l6 = 1i64;
            l7 = ops::i64_sub(l3, 1i64);
            'blk_5: {
                if ops::i64_le_u(l6, l7) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l7, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                }
            }
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = l16;
                } else {
                    s_i32_0 = l0;
                }
            }
        } else {
            s_i32_0 = l0;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_8596aa9f009f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l12 = ops::i64_add(l9, 1i64);
                    'blk_4: {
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
            'blk_5: {
                if ops::i32_eq(l11, 203i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_6;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l13 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l13, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l11, 6i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_10;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l14 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l14, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l14, host)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                    break 'blk_10;
                                } else {
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l11, 270i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l10, host)?;
                    l9 = ops::i64_add(l9, 1i64);
                    'blk_14: {
                        'blk_15: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l9, l8)) != 0 {
                                break 'blk_14;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l9, s_i32_2, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
                            l16 = s_i32_0;
                            'blk_16: {
                                if ops::i32_eq(l16, 255i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                                    l17 = ops::i64_add(l9, 1i64);
                                    'blk_17: {
                                        if ops::i64_lt_u(l17, l8) != 0 {
                                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l17, s_i32_3, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                                            l9 = ops::i64_add(l17, 1i64);
                                        } else {
                                            l9 = l17;
                                        }
                                    }
                                    continue 'blk_15;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, l15, host)?;
                            l9 = ops::i64_add(l9, 1i64);
                            'blk_18: {
                                if ops::i32_eq(l16, 271i32) != 0 {
                                    break 'blk_14;
                                } else {
                                }
                            }
                            continue 'blk_15;
                            break 'blk_15;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_19: {
                if ops::i32_ne(l11, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
                    'blk_20: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l18, host)?;
                            'blk_21: {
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
                            'blk_22: {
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
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l18, host)?;
                                    l31 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                                    l32 = s_i32_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_8596aa9f009f(vm, dispatch, g_map, c_map, l5, l32, l6, l3, l31, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l33 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
                                    'blk_24: {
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
                    'blk_25: {
                        if ops::i32_eq(l11, 1927i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l11, 260i32);
                        }
                    }
                    'blk_26: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l11, 1928i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l11, 261i32);
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    'blk_29: {
                                        if ops::i64_gt_u(l6, 0i64) != 0 {
                                            vm.deduct_1(host)?;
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
            'blk_30: {
                if ops::i32_ne(l35, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l35, host)?;
                    'blk_31: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
                            l36 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l36, host)?;
                            'blk_32: {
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
                            'blk_33: {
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
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l36, host)?;
                                    l49 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                                    l50 = s_i32_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_8596aa9f009f(vm, dispatch, g_map, c_map, l5, l50, l6, l3, l49, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l51 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                                    l5 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                                    'blk_35: {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l53, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l53, host)?;
                    'blk_37: {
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
                    'blk_38: {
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
                    'blk_39: {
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
                    'blk_40: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l72, 0i64, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_41: {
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
                    'blk_42: {
                        if l73 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l53, host)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    l78 = l5;
                                    l79 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 59i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                    ops::i32_store(vm, 0, l80, 4u32, 43i32)?;
                                    vm.deduct_1(host)?;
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
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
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
                            vm.deduct_1(host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 1i32, host)?;
                            'blk_45: {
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
                            ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l97, 16u32, l96)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l5, l72, l97, host)?;
                            l98 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                            'blk_46: {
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
                    let __call_res = Self::f_8596aa9f009f(vm, dispatch, g_map, c_map, l5, l104, l6, l76, l77, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l105 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l105, 4u32)?;
                    'blk_47: {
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
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l53, s_i32_1, host)?;
            'blk_48: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l53, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_49: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, l53, host)?;
                    'blk_50: {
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
                    'blk_51: {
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
                    'blk_52: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, l53, host)?;
                            l119 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, l6, host)?;
                            l120 = s_i32_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_8596aa9f009f(vm, dispatch, g_map, c_map, l5, l120, l6, l3, l119, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l121 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l121, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 4u32)?;
                            'blk_53: {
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
    pub fn f_d3f25ae6c9ba_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = l0;
            l3 = 1i32;
            l4 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l2)?;
            ops::i32_store8(vm, 0, l5, 4u32, l3)?;
            ops::i32_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_3;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_4;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = 0i64;
    let __t3 = l7;
    let __t4 = l8;
    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_d3f25ae6c9ba(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d3f25ae6c9ba_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b833a93f6e03(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    l3 = 2228224i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l6 = 3342335i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l8, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l0;
            l10 = 1i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store8(vm, 0, l14, 5u32, l11)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1114698i64;
    l17 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_2;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = 1114112i64;
    l20 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_6;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 5usize, l0, 1i32, l18, 1i32, l1, 0i32, l21, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l24 = l23;
            l25 = 0i32;
            l26 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l24)?;
            ops::i32_store8(vm, 0, l28, 4u32, l25)?;
            ops::i32_store8(vm, 0, l28, 5u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 8u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l32 = s_i32_0;
    l33 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l33, l32) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
            l34 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l34, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                l35 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l35, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l23, l35, host)?;
                        l36 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                l37 = l23;
                                l38 = 0i32;
                                l39 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                l40 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l41 = s_i32_0;
                                ops::i32_store(vm, 0, l41, 0u32, l37)?;
                                ops::i32_store8(vm, 0, l41, 4u32, l38)?;
                                ops::i32_store8(vm, 0, l41, 5u32, l39)?;
                                ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                l42 = l41;
                                return Ok(l42);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l43 = l23;
                                l44 = 1i32;
                                l45 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l46 = s_i32_0;
                                ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                l47 = l46;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l48 = s_i32_0;
                                ops::i32_store(vm, 0, l48, 0u32, l43)?;
                                ops::i32_store8(vm, 0, l48, 4u32, l44)?;
                                ops::i32_store8(vm, 0, l48, 5u32, l45)?;
                                ops::i32_store(vm, 0, l48, 8u32, l47)?;
                                l49 = l48;
                                return Ok(l49);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l34, 12u32)?;
                        l50 = 1114684i64;
                        l51 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l52 = s_i32_2;
                        ops::i64_store(vm, 0, l52, 0u32, l50)?;
                        ops::i64_store(vm, 0, l52, 8u32, l51)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l23, s_i32_1, l52, host)?;
                        l53 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                        l23 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
                        'blk_11: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l54 = l23;
                                l55 = 0i32;
                                l56 = 0i32;
                                s_i32_0 = ops::i32_load(vm, 0, l53, 12u32)?;
                                l57 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                l58 = s_i32_0;
                                ops::i32_store(vm, 0, l58, 0u32, l54)?;
                                ops::i32_store8(vm, 0, l58, 4u32, l55)?;
                                ops::i32_store8(vm, 0, l58, 5u32, l56)?;
                                ops::i32_store(vm, 0, l58, 8u32, l57)?;
                                l59 = l58;
                                return Ok(l59);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
                        l60 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                        l61 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                        l62 = s_i32_0;
                        l63 = 0i32;
                        'blk_12: {
                            'blk_13: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l63, l62) != 0 {
                                    break 'blk_12;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 4i32)), 0u32)?;
                                l64 = s_i32_0;
                                'blk_14: {
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l65 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l65, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l23, l65, host)?;
                                            l66 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
                                            l23 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l67 = l23;
                                                    l68 = 0i32;
                                                    l69 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                                                    l70 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l71 = s_i32_0;
                                                    ops::i32_store(vm, 0, l71, 0u32, l67)?;
                                                    ops::i32_store8(vm, 0, l71, 4u32, l68)?;
                                                    ops::i32_store8(vm, 0, l71, 5u32, l69)?;
                                                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                                                    l72 = l71;
                                                    return Ok(l72);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                                                    l73 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                                                    'blk_18: {
                                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                            l74 = 1114112i64;
                                                            l75 = 0i64;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l76 = s_i32_2;
                                                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l73, 0i64, l76, host)?;
                                                            l77 = 1114372i64;
                                                            l78 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l79 = s_i32_1;
                                                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l79, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_19: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l73, 0i64, host)?;
                                                            l80 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
                                                            'blk_20: {
                                                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
                                                                    l81 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                                                                    l73 = s_i32_0;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l80, 8u32)?;
                                                                    l82 = s_i32_0;
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l73, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l83 = l23;
                                                            l84 = 1i32;
                                                            l85 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l86 = s_i32_0;
                                                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                                            l87 = l86;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l88 = s_i32_0;
                                                            ops::i32_store(vm, 0, l88, 0u32, l83)?;
                                                            ops::i32_store8(vm, 0, l88, 4u32, l84)?;
                                                            ops::i32_store8(vm, 0, l88, 5u32, l85)?;
                                                            ops::i32_store(vm, 0, l88, 8u32, l87)?;
                                                            l89 = l88;
                                                            return Ok(l89);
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
                                l63 = ops::i32_add(l63, 1i32);
                                continue 'blk_13;
                                break 'blk_13;
                            }
                        }
                    } else {
                    }
                }
            }
            l33 = ops::i32_add(l33, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l90 = l23;
    l91 = 1i32;
    l92 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
    l94 = l93;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l95 = s_i32_0;
    ops::i32_store(vm, 0, l95, 0u32, l90)?;
    ops::i32_store8(vm, 0, l95, 4u32, l91)?;
    ops::i32_store8(vm, 0, l95, 5u32, l92)?;
    ops::i32_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_6b514a5ef125(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114696i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = 1114682i64;
    l6 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_3;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, l1, l7, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = l8;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l8;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114723i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    l16 = 1114683i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    l20 = 1114726i64;
    l21 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l24, 16u32, l15)?;
    ops::i32_store(vm, 0, l24, 20u32, l19)?;
    ops::i32_store(vm, 0, l24, 24u32, l23)?;
    l25 = l24;
    l26 = l25;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    l28 = s_i32_0;
    l29 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l29, l28) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
            l30 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l9, l1, l30, host)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                'blk_6: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l32 = l9;
                        l33 = 0i32;
                        l34 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 12u32)?;
                        l35 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l36 = s_i32_0;
                        ops::i32_store(vm, 0, l36, 0u32, l32)?;
                        ops::i32_store8(vm, 0, l36, 4u32, l33)?;
                        ops::i32_store8(vm, 0, l36, 5u32, l34)?;
                        ops::i32_store(vm, 0, l36, 8u32, l35)?;
                        l37 = l36;
                        return Ok(l37);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                l40 = s_i32_0;
                l41 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l41, l40) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l39, ops::i32_mul(l41, 4i32)), 0u32)?;
                        l42 = s_i32_0;
                        'blk_9: {
                            s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, s_i32_1, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                            l9 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l44 = l43;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 5u32)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l45 = l43;
                                    return Ok(l45);
                                } else {
                                }
                            }
                        }
                        l41 = ops::i32_add(l41, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
            }
            l29 = ops::i32_add(l29, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l46 = l9;
    l47 = 1i32;
    l48 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
    l50 = l49;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l51 = s_i32_0;
    ops::i32_store(vm, 0, l51, 0u32, l46)?;
    ops::i32_store8(vm, 0, l51, 4u32, l47)?;
    ops::i32_store8(vm, 0, l51, 5u32, l48)?;
    ops::i32_store(vm, 0, l51, 8u32, l50)?;
    l52 = l51;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_a4216dd48a60_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114696i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l5 = 1114682i64;
    l6 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_3;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    let __t0 = l0;
    let __t1 = l4;
    let __t2 = s_i32_2;
    let __t3 = l7;
    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_a4216dd48a60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a4216dd48a60_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ecaafb90cd9f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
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
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l1, 1i64) != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_2;
            }
            l5 = l4;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l6 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l5, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l6)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    s_i32_0 = l8;
                } else {
                    l9 = 0i32;
                    l10 = 0i64;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    l18 = 0i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    l26 = 0i32;
                    l27 = 0i32;
                    l28 = 0i32;
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, l13)?;
                    ops::i32_store(vm, 0, l34, 4u32, l17)?;
                    ops::i32_store(vm, 0, l34, 8u32, l21)?;
                    ops::i32_store(vm, 0, l34, 12u32, l25)?;
                    ops::i32_store8(vm, 0, l34, 16u32, l26)?;
                    ops::i32_store8(vm, 0, l34, 17u32, l27)?;
                    ops::i32_store8(vm, 0, l34, 18u32, l28)?;
                    ops::i32_store8(vm, 0, l34, 19u32, l29)?;
                    ops::i32_store(vm, 0, l34, 20u32, l31)?;
                    ops::i32_store(vm, 0, l34, 24u32, l33)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l9)?;
                    ops::i32_store(vm, 0, l36, 4u32, l35)?;
                    s_i32_0 = l36;
                }
            }
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = l38;
                } else {
                    break 'blk_2;
                }
            }
            l39 = s_i32_0;
            l40 = l4;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l40, 0i64)) != 0 {
                        break 'blk_6;
                    }
                    l41 = ops::i64_sub(l40, 1i64);
                    l42 = l41;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l42, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l43 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l42, host)?;
                            l44 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l45 = s_i32_0;
                            ops::i32_store8(vm, 0, l45, 0u32, l43)?;
                            ops::i32_store(vm, 0, l45, 4u32, l44)?;
                            s_i32_0 = l45;
                        } else {
                            l46 = 0i32;
                            l47 = 0i64;
                            l48 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i64_store(vm, 0, l49, 0u32, l47)?;
                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                            l50 = l49;
                            l51 = 0i64;
                            l52 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i64_store(vm, 0, l53, 0u32, l51)?;
                            ops::i64_store(vm, 0, l53, 8u32, l52)?;
                            l54 = l53;
                            l55 = 0i64;
                            l56 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            l59 = 0i64;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            l62 = l61;
                            l63 = 0i32;
                            l64 = 0i32;
                            l65 = 0i32;
                            l66 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            l68 = l67;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, l50)?;
                            ops::i32_store(vm, 0, l71, 4u32, l54)?;
                            ops::i32_store(vm, 0, l71, 8u32, l58)?;
                            ops::i32_store(vm, 0, l71, 12u32, l62)?;
                            ops::i32_store8(vm, 0, l71, 16u32, l63)?;
                            ops::i32_store8(vm, 0, l71, 17u32, l64)?;
                            ops::i32_store8(vm, 0, l71, 18u32, l65)?;
                            ops::i32_store8(vm, 0, l71, 19u32, l66)?;
                            ops::i32_store(vm, 0, l71, 20u32, l68)?;
                            ops::i32_store(vm, 0, l71, 24u32, l70)?;
                            l72 = l71;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l46)?;
                            ops::i32_store(vm, 0, l73, 4u32, l72)?;
                            s_i32_0 = l73;
                        }
                    }
                    l74 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                            l75 = s_i32_0;
                            s_i32_0 = l75;
                        } else {
                            break 'blk_6;
                        }
                    }
                    l76 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 16u32)?;
                    l77 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l76, 16u32)?;
                    l78 = s_i32_0;
                    'blk_10: {
                        if l77 != 0 {
                            s_i32_0 = ops::i32_eqz(l78);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_12: {
                                if ops::i32_eq(l77, l78) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l76, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                    l79 = s_i32_0;
                    'blk_13: {
                        if ops::i32_eqz(l79) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                    l80 = l40;
                    l81 = l76;
                    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l80, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l3, l80, l81, host)?;
                            l82 = 1i32;
                            l83 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                            ops::i32_store8(vm, 0, l84, 1u32, l83)?;
                            s_i32_0 = l84;
                        } else {
                            l85 = 0i32;
                            l86 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                            l87 = s_i32_0;
                            ops::i32_store8(vm, 0, l87, 0u32, l85)?;
                            ops::i32_store8(vm, 0, l87, 1u32, l86)?;
                            s_i32_0 = l87;
                        }
                    }
                    l88 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l88, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l88, 1u32)?;
                            l89 = s_i32_0;
                            break 'blk_6;
                        }
                    }
                    l40 = l41;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l90 = l40;
            l91 = l39;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l90, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 6usize, l3, l90, l91, host)?;
                    l92 = 1i32;
                    l93 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store8(vm, 0, l94, 0u32, l92)?;
                    ops::i32_store8(vm, 0, l94, 1u32, l93)?;
                    s_i32_0 = l94;
                } else {
                    l95 = 0i32;
                    l96 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l95)?;
                    ops::i32_store8(vm, 0, l97, 1u32, l96)?;
                    s_i32_0 = l97;
                }
            }
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l98, 0u32)?;
            'blk_17: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l98, 1u32)?;
                    l99 = s_i32_0;
                    break 'blk_2;
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l3, host)?;
    l100 = s_i32_0;
    return Ok(l100);
    }

    #[inline(never)]
    pub fn f_108f16cb088f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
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
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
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
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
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
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 1114696i64;
    l2 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_2;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_4;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = 1114707i64;
    l8 = 0i64;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_6;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, 1i32, l3, 0i32, l6, 1i32, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store(vm, 0, l17, 8u32, l15)?;
            ops::i32_store(vm, 0, l17, 12u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                l26 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l26, host)?;
                l27 = s_i32_0;
                l28 = 0i32;
                l29 = 0i64;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_5;
                        }
                        l30 = l29;
                        s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                        'blk_7: {
                            if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l31 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l20, l30, host)?;
                                l32 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l33 = s_i32_0;
                                ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                                ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                s_i32_0 = l33;
                            } else {
                                l34 = 0i32;
                                l35 = 0i64;
                                l36 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l37 = s_i32_0;
                                ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                l38 = l37;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l39 = s_i32_0;
                                ops::i32_store8(vm, 0, l39, 0u32, l34)?;
                                ops::i32_store(vm, 0, l39, 4u32, l38)?;
                                s_i32_0 = l39;
                            }
                        }
                        l40 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                        'blk_8: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                l41 = s_i32_0;
                                s_i32_0 = l41;
                            } else {
                                break 'blk_5;
                            }
                        }
                        l42 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l27, host)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                l28 = 1i32;
                                break 'blk_5;
                            } else {
                            }
                        }
                        l29 = ops::i64_add(l29, 1i64);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                'blk_10: {
                    if l28 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l20, l27, host)?;
                l43 = 1114722i64;
                l44 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l45 = s_i32_2;
                ops::i64_store(vm, 0, l45, 0u32, l43)?;
                ops::i64_store(vm, 0, l45, 8u32, l44)?;
                s_i32_4 = ops::i32_load(vm, 0, l25, 0u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_4, host)?;
                l46 = 1114112i64;
                l47 = 0i64;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l48 = s_i32_6;
                ops::i64_store(vm, 0, l48, 0u32, l46)?;
                ops::i64_store(vm, 0, l48, 8u32, l47)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 2usize, l11, 1i32, l45, 1i32, s_i32_4, 0i32, l48, host)?;
                l49 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l50 = l11;
                        l51 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l52 = s_i32_0;
                        ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
                        ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
                        l53 = l52;
                        s_i32_0 = ops::i32_load(vm, 0, l49, 12u32)?;
                        l54 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l55 = s_i32_0;
                        ops::i32_store(vm, 0, l55, 0u32, l50)?;
                        ops::i32_store8(vm, 0, l55, 4u32, l51)?;
                        ops::i32_store(vm, 0, l55, 8u32, l53)?;
                        ops::i32_store(vm, 0, l55, 12u32, l54)?;
                        l56 = l55;
                        return Ok(l56);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_12: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                l57 = s_i32_0;
                l58 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                'blk_13: {
                    if ops::i64_lt_u(l58, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l59 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l57, l58, host)?;
                        l60 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l61 = s_i32_0;
                        ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                        ops::i32_store(vm, 0, l61, 4u32, l60)?;
                        s_i32_0 = l61;
                    } else {
                        l62 = 0i32;
                        l63 = 0i64;
                        l64 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l65 = s_i32_0;
                        ops::i64_store(vm, 0, l65, 0u32, l63)?;
                        ops::i64_store(vm, 0, l65, 8u32, l64)?;
                        l66 = l65;
                        l67 = 0i64;
                        l68 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l69 = s_i32_0;
                        ops::i64_store(vm, 0, l69, 0u32, l67)?;
                        ops::i64_store(vm, 0, l69, 8u32, l68)?;
                        l70 = l69;
                        l71 = 0i64;
                        l72 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l73 = s_i32_0;
                        ops::i64_store(vm, 0, l73, 0u32, l71)?;
                        ops::i64_store(vm, 0, l73, 8u32, l72)?;
                        l74 = l73;
                        l75 = 0i64;
                        l76 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l77 = s_i32_0;
                        ops::i64_store(vm, 0, l77, 0u32, l75)?;
                        ops::i64_store(vm, 0, l77, 8u32, l76)?;
                        l78 = l77;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l79 = s_i32_0;
                        ops::i32_store(vm, 0, l79, 0u32, l66)?;
                        ops::i32_store(vm, 0, l79, 4u32, l70)?;
                        ops::i32_store(vm, 0, l79, 8u32, l74)?;
                        ops::i32_store(vm, 0, l79, 12u32, l78)?;
                        l80 = l79;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l81 = s_i32_0;
                        ops::i32_store8(vm, 0, l81, 0u32, l62)?;
                        ops::i32_store(vm, 0, l81, 4u32, l80)?;
                        s_i32_0 = l81;
                    }
                }
                l82 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
                'blk_14: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                        l83 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l83, 12u32)?;
                    } else {
                        break 'blk_4;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l84 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l84, host)?;
                'blk_15: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l11, l84, host)?;
                l85 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        l86 = l11;
                        vm.deduct_1(host)?;
                        l87 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l88 = s_i32_0;
                        ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                        ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                        l89 = l88;
                        s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                        l90 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l91 = s_i32_0;
                        ops::i32_store(vm, 0, l91, 0u32, l86)?;
                        ops::i32_store8(vm, 0, l91, 4u32, l87)?;
                        ops::i32_store(vm, 0, l91, 8u32, l89)?;
                        ops::i32_store(vm, 0, l91, 12u32, l90)?;
                        l92 = l91;
                        return Ok(l92);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l85, 4u32)?;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, 1i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l85, 8u32)?;
                l93 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
                'blk_18: {
                    if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l94 = 1114112i64;
                        l95 = 0i64;
                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l96 = s_i32_2;
                        ops::i64_store(vm, 0, l96, 0u32, l94)?;
                        ops::i64_store(vm, 0, l96, 8u32, l95)?;
                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l93, 0i64, l96, host)?;
                        l97 = 1114414i64;
                        l98 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l99 = s_i32_1;
                        ops::i64_store(vm, 0, l99, 0u32, l97)?;
                        ops::i64_store(vm, 0, l99, 8u32, l98)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l99, host)?;
                        s_i32_0 = ops::i32_eqz(s_i32_0);
                    }
                }
                'blk_19: {
                    if s_i32_0 != 0 {
                        break 'blk_4;
                    } else {
                    }
                }
                l100 = 1114112i64;
                l101 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l102 = s_i32_2;
                ops::i64_store(vm, 0, l102, 0u32, l100)?;
                ops::i64_store(vm, 0, l102, 8u32, l101)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l93, 1i64, l102, host)?;
                l103 = s_i32_0;
                l104 = 1114112i64;
                l105 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l106 = s_i32_2;
                ops::i64_store(vm, 0, l106, 0u32, l104)?;
                ops::i64_store(vm, 0, l106, 8u32, l105)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l93, 2i64, l106, host)?;
                l107 = s_i32_0;
                l108 = l26;
                l109 = l27;
                l110 = l103;
                l111 = l107;
                l112 = 0i32;
                l113 = 0i32;
                l114 = 0i32;
                l115 = 0i32;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l116 = s_i32_1;
                ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                l117 = l116;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l118 = s_i32_1;
                ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                l119 = l118;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                l120 = s_i32_1;
                ops::i32_store(vm, 0, l120, 0u32, l108)?;
                ops::i32_store(vm, 0, l120, 4u32, l109)?;
                ops::i32_store(vm, 0, l120, 8u32, l110)?;
                ops::i32_store(vm, 0, l120, 12u32, l111)?;
                ops::i32_store8(vm, 0, l120, 16u32, l112)?;
                ops::i32_store8(vm, 0, l120, 17u32, l113)?;
                ops::i32_store8(vm, 0, l120, 18u32, l114)?;
                ops::i32_store8(vm, 0, l120, 19u32, l115)?;
                ops::i32_store(vm, 0, l120, 20u32, l117)?;
                ops::i32_store(vm, 0, l120, 24u32, l119)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l19, l120, host)?;
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l121 = l11;
    l122 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l19, host)?;
    l123 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
    l125 = l124;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i32_store(vm, 0, l126, 0u32, l121)?;
    ops::i32_store8(vm, 0, l126, 4u32, l122)?;
    ops::i32_store(vm, 0, l126, 8u32, l123)?;
    ops::i32_store(vm, 0, l126, 12u32, l125)?;
    l127 = l126;
    return Ok(l127);
    }

    #[inline(never)]
    pub fn f_aae20f87b9e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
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
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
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
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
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
    let mut l242: i64 = 0i64;
    let mut l243: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l4 = l0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l4)?;
            ops::i32_store8(vm, 0, l10, 4u32, l5)?;
            ops::i32_store(vm, 0, l10, 8u32, l7)?;
            ops::i32_store(vm, 0, l10, 12u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l3, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l12;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            l17 = l16;
            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l14)?;
            ops::i32_store8(vm, 0, l19, 4u32, l15)?;
            ops::i32_store(vm, 0, l19, 8u32, l17)?;
            ops::i32_store(vm, 0, l19, 12u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l23 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l26 = s_i32_0;
    l27 = l2;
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
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, l31, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l24, -1i64, host)?;
                dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, -1i64, host)?;
                l32 = 0i32;
                l33 = 0i64;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                        if ops::i32_eqz(ops::i64_lt_u(l33, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                            break 'blk_6;
                        }
                        l34 = l33;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l35 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l26, l34, host)?;
                                l36 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l37 = s_i32_0;
                                ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                                ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                s_i32_0 = l37;
                            } else {
                                l38 = 0i32;
                                l39 = 0i64;
                                l40 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l41 = s_i32_0;
                                ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                l42 = l41;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                l43 = s_i32_0;
                                ops::i32_store8(vm, 0, l43, 0u32, l38)?;
                                ops::i32_store(vm, 0, l43, 4u32, l42)?;
                                s_i32_0 = l43;
                            }
                        }
                        l44 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                l45 = s_i32_0;
                                s_i32_0 = l45;
                            } else {
                                break 'blk_6;
                            }
                        }
                        l46 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l46, l31, host)?;
                        'blk_10: {
                            if s_i32_0 != 0 {
                                l32 = 1i32;
                                break 'blk_6;
                            } else {
                            }
                        }
                        l33 = ops::i64_add(l33, 1i64);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
                'blk_11: {
                    if ops::i32_eqz(l32) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l26, l31, host)?;
                    } else {
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l47 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l47, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_12;
            }
            l48 = l47;
            s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
            'blk_14: {
                if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l23, l48, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 0i32;
                    l53 = 0i64;
                    l54 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store8(vm, 0, l57, 0u32, l52)?;
                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                    s_i32_0 = l57;
                }
            }
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                    l59 = s_i32_0;
                    s_i32_0 = l59;
                } else {
                    break 'blk_12;
                }
            }
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
            l61 = s_i32_0;
            l62 = l1;
            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
            l64 = s_i32_0;
            l65 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l65, l64) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l63, ops::i32_mul(l65, 4i32)), 0u32)?;
                    l66 = s_i32_0;
                    'blk_18: {
                        s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l60, host)?;
                        'blk_19: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l61, l66, host)?;
                            } else {
                            }
                        }
                    }
                    l65 = ops::i32_add(l65, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            'blk_20: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l61, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l68 = s_i32_0;
                    l69 = l67;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                    l71 = s_i32_0;
                    l72 = 0i32;
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l72, l71) != 0 {
                                break 'blk_21;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l70, ops::i32_mul(l72, 4i32)), 0u32)?;
                            l73 = s_i32_0;
                            'blk_23: {
                                s_i32_1 = ops::i32_load(vm, 0, l73, 4u32)?;
                                l74 = 1114392i64;
                                l75 = 0i64;
                                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                l76 = s_i32_2;
                                ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l12, s_i32_1, l76, 1i32, host)?;
                                l77 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
                                'blk_24: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l78 = l12;
                                        l79 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l80 = s_i32_0;
                                        ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                                        ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                                        l81 = l80;
                                        s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                                        l82 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l83 = s_i32_0;
                                        ops::i32_store(vm, 0, l83, 0u32, l78)?;
                                        ops::i32_store8(vm, 0, l83, 4u32, l79)?;
                                        ops::i32_store(vm, 0, l83, 8u32, l81)?;
                                        ops::i32_store(vm, 0, l83, 12u32, l82)?;
                                        l84 = l83;
                                        return Ok(l84);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 5u32)?;
                                l85 = s_i32_0;
                                'blk_25: {
                                    if ops::i32_eqz(l85) != 0 {
                                        s_i32_1 = ops::i32_load(vm, 0, l73, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l12, s_i32_1, host)?;
                                        l86 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                                        l12 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l86, 4u32)?;
                                        'blk_26: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l87 = l12;
                                                l88 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l89 = s_i32_0;
                                                ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                                ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                                l90 = l89;
                                                s_i32_0 = ops::i32_load(vm, 0, l86, 8u32)?;
                                                l91 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l92 = s_i32_0;
                                                ops::i32_store(vm, 0, l92, 0u32, l87)?;
                                                ops::i32_store8(vm, 0, l92, 4u32, l88)?;
                                                ops::i32_store(vm, 0, l92, 8u32, l90)?;
                                                ops::i32_store(vm, 0, l92, 12u32, l91)?;
                                                l93 = l92;
                                                return Ok(l93);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l86, 5u32)?;
                                        l85 = s_i32_0;
                                    } else {
                                    }
                                }
                                'blk_27: {
                                    if l85 != 0 {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l68, l73, host)?;
                                    } else {
                                    }
                                }
                            }
                            l72 = ops::i32_add(l72, 1i32);
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l68, host)?;
                    l94 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l95 = s_i32_0;
                            l96 = l94;
                            s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                            l97 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                            l98 = s_i32_0;
                            l99 = 0i32;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l99, l98) != 0 {
                                        break 'blk_29;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l97, ops::i32_mul(l99, 4i32)), 0u32)?;
                                    l100 = s_i32_0;
                                    'blk_31: {
                                        s_i32_1 = ops::i32_load(vm, 0, l100, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l12, s_i32_1, host)?;
                                        l101 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                                        l12 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l101, 4u32)?;
                                        'blk_32: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l102 = l12;
                                                l103 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l104 = s_i32_0;
                                                ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                                                ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                                                l105 = l104;
                                                s_i32_0 = ops::i32_load(vm, 0, l101, 8u32)?;
                                                l106 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                l107 = s_i32_0;
                                                ops::i32_store(vm, 0, l107, 0u32, l102)?;
                                                ops::i32_store8(vm, 0, l107, 4u32, l103)?;
                                                ops::i32_store(vm, 0, l107, 8u32, l105)?;
                                                ops::i32_store(vm, 0, l107, 12u32, l106)?;
                                                l108 = l107;
                                                return Ok(l108);
                                            } else {
                                            }
                                        }
                                        l109 = l100;
                                        s_i32_1 = ops::i32_load8_u(vm, 0, l101, 5u32)?;
                                        l110 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                        l111 = s_i32_1;
                                        vm.memory_copy(0, 0, l111, l109, 28i32, host)?;
                                        ops::i32_store8(vm, 0, l111, 16u32, l110)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l95, l111, host)?;
                                    }
                                    l99 = ops::i32_add(l99, 1i32);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l95, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                            l94 = s_i32_0;
                        } else {
                        }
                    }
                    l112 = l94;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
                    l113 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
                    l114 = s_i32_0;
                    l115 = 0i32;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l115, l114) != 0 {
                                break 'blk_33;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l113, ops::i32_mul(l115, 4i32)), 0u32)?;
                            l116 = s_i32_0;
                            'blk_35: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l12, l116, host)?;
                                l117 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                'blk_36: {
                                    if s_i32_0 != 0 {
                                        l118 = l12;
                                        l119 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l120 = s_i32_0;
                                        ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                                        ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                                        l121 = l120;
                                        s_i32_0 = ops::i32_load(vm, 0, l117, 12u32)?;
                                        l122 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l123 = s_i32_0;
                                        ops::i32_store(vm, 0, l123, 0u32, l118)?;
                                        ops::i32_store8(vm, 0, l123, 4u32, l119)?;
                                        ops::i32_store(vm, 0, l123, 8u32, l121)?;
                                        ops::i32_store(vm, 0, l123, 12u32, l122)?;
                                        l124 = l123;
                                        return Ok(l124);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l117, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 0i32, host)?;
                                'blk_37: {
                                    if s_i32_0 != 0 {
                                        break 'blk_35;
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l117, 8u32)?;
                                l125 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                l126 = ops::i64_extend_i32_u(s_i32_0);
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l22, l125, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l125, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                l127 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l21, l127, host)?;
                                'blk_38: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                        l128 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l128, l125, host)?;
                                        l129 = l47;
                                        'blk_39: {
                                            'blk_40: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(1i32) != 0 {
                                                    break 'blk_39;
                                                }
                                                l130 = l129;
                                                s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                                                'blk_41: {
                                                    if ops::i64_lt_u(l130, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l131 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l25, l130, host)?;
                                                        l132 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l133 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l133, 0u32, l131)?;
                                                        ops::i64_store(vm, 0, l133, 8u32, l132)?;
                                                        s_i32_0 = l133;
                                                    } else {
                                                        l134 = 0i32;
                                                        l135 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l136 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l136, 0u32, l134)?;
                                                        ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                                        s_i32_0 = l136;
                                                    }
                                                }
                                                l137 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l137, 0u32)?;
                                                'blk_42: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l137, 8u32)?;
                                                        l138 = s_i64_0;
                                                        s_i64_0 = l138;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l139 = s_i64_0;
                                                'blk_43: {
                                                    if ops::i64_eq(l139, -1i64) != 0 {
                                                        break 'blk_39;
                                                    } else {
                                                    }
                                                }
                                                l140 = l139;
                                                s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                                                'blk_44: {
                                                    if ops::i64_lt_u(l140, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l141 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l22, l140, host)?;
                                                        l142 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l143 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l143, 0u32, l141)?;
                                                        ops::i32_store(vm, 0, l143, 4u32, l142)?;
                                                        s_i32_0 = l143;
                                                    } else {
                                                        l144 = 0i32;
                                                        l145 = 0i64;
                                                        l146 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l147 = s_i32_0;
                                                        ops::i64_store(vm, 0, l147, 0u32, l145)?;
                                                        ops::i64_store(vm, 0, l147, 8u32, l146)?;
                                                        l148 = l147;
                                                        l149 = 0i64;
                                                        l150 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l151 = s_i32_0;
                                                        ops::i64_store(vm, 0, l151, 0u32, l149)?;
                                                        ops::i64_store(vm, 0, l151, 8u32, l150)?;
                                                        l152 = l151;
                                                        l153 = 0i64;
                                                        l154 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l155 = s_i32_0;
                                                        ops::i64_store(vm, 0, l155, 0u32, l153)?;
                                                        ops::i64_store(vm, 0, l155, 8u32, l154)?;
                                                        l156 = l155;
                                                        l157 = 0i64;
                                                        l158 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l159 = s_i32_0;
                                                        ops::i64_store(vm, 0, l159, 0u32, l157)?;
                                                        ops::i64_store(vm, 0, l159, 8u32, l158)?;
                                                        l160 = l159;
                                                        l161 = 0i32;
                                                        l162 = 0i32;
                                                        l163 = 0i32;
                                                        l164 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l165 = s_i32_0;
                                                        ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                                                        ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                                                        l166 = l165;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l167 = s_i32_0;
                                                        ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                                        ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                                        l168 = l167;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l169 = s_i32_0;
                                                        ops::i32_store(vm, 0, l169, 0u32, l148)?;
                                                        ops::i32_store(vm, 0, l169, 4u32, l152)?;
                                                        ops::i32_store(vm, 0, l169, 8u32, l156)?;
                                                        ops::i32_store(vm, 0, l169, 12u32, l160)?;
                                                        ops::i32_store8(vm, 0, l169, 16u32, l161)?;
                                                        ops::i32_store8(vm, 0, l169, 17u32, l162)?;
                                                        ops::i32_store8(vm, 0, l169, 18u32, l163)?;
                                                        ops::i32_store8(vm, 0, l169, 19u32, l164)?;
                                                        ops::i32_store(vm, 0, l169, 20u32, l166)?;
                                                        ops::i32_store(vm, 0, l169, 24u32, l168)?;
                                                        l170 = l169;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l171 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l171, 0u32, l144)?;
                                                        ops::i32_store(vm, 0, l171, 4u32, l170)?;
                                                        s_i32_0 = l171;
                                                    }
                                                }
                                                l172 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l172, 0u32)?;
                                                'blk_45: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
                                                        l173 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l128, l173, host)?;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l174 = l129;
                                                s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                                                'blk_46: {
                                                    if ops::i64_lt_u(l174, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l175 = 1i32;
                                                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l24, l174, host)?;
                                                        l176 = s_i64_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l177 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l177, 0u32, l175)?;
                                                        ops::i64_store(vm, 0, l177, 8u32, l176)?;
                                                        s_i32_0 = l177;
                                                    } else {
                                                        l178 = 0i32;
                                                        l179 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l180 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l180, 0u32, l178)?;
                                                        ops::i64_store(vm, 0, l180, 8u32, l179)?;
                                                        s_i32_0 = l180;
                                                    }
                                                }
                                                l181 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l181, 0u32)?;
                                                'blk_47: {
                                                    if s_i32_0 != 0 {
                                                        s_i64_0 = ops::i64_load(vm, 0, l181, 8u32)?;
                                                        l182 = s_i64_0;
                                                        s_i64_0 = l182;
                                                    } else {
                                                        break 'blk_39;
                                                    }
                                                }
                                                l129 = s_i64_0;
                                                continue 'blk_40;
                                                break 'blk_40;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l128, host)?;
                                        l183 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l183, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l184 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l183, 4u32)?;
                                        l185 = ops::i64_extend_i32_u(s_i32_0);
                                        'blk_48: {
                                            'blk_49: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_eqz(ops::i64_gt_u(l185, 0i64)) != 0 {
                                                    break 'blk_48;
                                                }
                                                l185 = ops::i64_sub(l185, 1i64);
                                                l186 = l183;
                                                l187 = l185;
                                                s_i32_1 = ops::i32_load(vm, 0, l186, 4u32)?;
                                                'blk_50: {
                                                    if ops::i64_lt_u(l187, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l188 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l186, l187, host)?;
                                                        l189 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l190 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l190, 0u32, l188)?;
                                                        ops::i32_store(vm, 0, l190, 4u32, l189)?;
                                                        s_i32_0 = l190;
                                                    } else {
                                                        l191 = 0i32;
                                                        l192 = 0i64;
                                                        l193 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l194 = s_i32_0;
                                                        ops::i64_store(vm, 0, l194, 0u32, l192)?;
                                                        ops::i64_store(vm, 0, l194, 8u32, l193)?;
                                                        l195 = l194;
                                                        l196 = 0i64;
                                                        l197 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l198 = s_i32_0;
                                                        ops::i64_store(vm, 0, l198, 0u32, l196)?;
                                                        ops::i64_store(vm, 0, l198, 8u32, l197)?;
                                                        l199 = l198;
                                                        l200 = 0i64;
                                                        l201 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l202 = s_i32_0;
                                                        ops::i64_store(vm, 0, l202, 0u32, l200)?;
                                                        ops::i64_store(vm, 0, l202, 8u32, l201)?;
                                                        l203 = l202;
                                                        l204 = 0i64;
                                                        l205 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l206 = s_i32_0;
                                                        ops::i64_store(vm, 0, l206, 0u32, l204)?;
                                                        ops::i64_store(vm, 0, l206, 8u32, l205)?;
                                                        l207 = l206;
                                                        l208 = 0i32;
                                                        l209 = 0i32;
                                                        l210 = 0i32;
                                                        l211 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l212 = s_i32_0;
                                                        ops::i32_store(vm, 0, l212, 0u32, ops::i32_add(l212, 16i32))?;
                                                        ops::i32_store(vm, 0, l212, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l212, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l212, 12u32, 1i32)?;
                                                        l213 = l212;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                        l214 = s_i32_0;
                                                        ops::i32_store(vm, 0, l214, 0u32, ops::i32_add(l214, 16i32))?;
                                                        ops::i32_store(vm, 0, l214, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l214, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l214, 12u32, 1i32)?;
                                                        l215 = l214;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                                                        l216 = s_i32_0;
                                                        ops::i32_store(vm, 0, l216, 0u32, l195)?;
                                                        ops::i32_store(vm, 0, l216, 4u32, l199)?;
                                                        ops::i32_store(vm, 0, l216, 8u32, l203)?;
                                                        ops::i32_store(vm, 0, l216, 12u32, l207)?;
                                                        ops::i32_store8(vm, 0, l216, 16u32, l208)?;
                                                        ops::i32_store8(vm, 0, l216, 17u32, l209)?;
                                                        ops::i32_store8(vm, 0, l216, 18u32, l210)?;
                                                        ops::i32_store8(vm, 0, l216, 19u32, l211)?;
                                                        ops::i32_store(vm, 0, l216, 20u32, l213)?;
                                                        ops::i32_store(vm, 0, l216, 24u32, l215)?;
                                                        l217 = l216;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                        l218 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l218, 0u32, l191)?;
                                                        ops::i32_store(vm, 0, l218, 4u32, l217)?;
                                                        s_i32_0 = l218;
                                                    }
                                                }
                                                l219 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l219, 0u32)?;
                                                'blk_51: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l219, 4u32)?;
                                                        l220 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l184, l220, host)?;
                                                    } else {
                                                    }
                                                }
                                                continue 'blk_49;
                                                break 'blk_49;
                                            }
                                        }
                                        l221 = l12;
                                        l222 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l184, host)?;
                                        l223 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l224 = s_i32_0;
                                        ops::i32_store(vm, 0, l224, 0u32, ops::i32_add(l224, 16i32))?;
                                        ops::i32_store(vm, 0, l224, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l224, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l224, 12u32, 1i32)?;
                                        l225 = l224;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l226 = s_i32_0;
                                        ops::i32_store(vm, 0, l226, 0u32, l221)?;
                                        ops::i32_store8(vm, 0, l226, 4u32, l222)?;
                                        ops::i32_store(vm, 0, l226, 8u32, l223)?;
                                        ops::i32_store(vm, 0, l226, 12u32, l225)?;
                                        l227 = l226;
                                        return Ok(l227);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l125, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, s_i32_1, host)?;
                                l228 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l228, 0u32)?;
                                l12 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l228, 4u32)?;
                                'blk_52: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l229 = l12;
                                        l230 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l231 = s_i32_0;
                                        ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                                        ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                                        l232 = l231;
                                        s_i32_0 = ops::i32_load(vm, 0, l228, 12u32)?;
                                        l233 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                        l234 = s_i32_0;
                                        ops::i32_store(vm, 0, l234, 0u32, l229)?;
                                        ops::i32_store8(vm, 0, l234, 4u32, l230)?;
                                        ops::i32_store(vm, 0, l234, 8u32, l232)?;
                                        ops::i32_store(vm, 0, l234, 12u32, l233)?;
                                        l235 = l234;
                                        return Ok(l235);
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l228, 8u32)?;
                                l236 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l236, 0u32)?;
                                l237 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l236, 4u32)?;
                                l238 = s_i32_0;
                                l239 = 0i32;
                                'blk_53: {
                                    'blk_54: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l239, l238) != 0 {
                                            break 'blk_53;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l237, ops::i32_mul(l239, 4i32)), 0u32)?;
                                        l240 = s_i32_0;
                                        'blk_55: {
                                            l241 = 0i32;
                                            l242 = 0i64;
                                            'blk_56: {
                                                'blk_57: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l242, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                        break 'blk_56;
                                                    }
                                                    l243 = l242;
                                                    s_i32_1 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                    'blk_58: {
                                                        if ops::i64_lt_u(l243, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l244 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l26, l243, host)?;
                                                            l245 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l246 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l246, 0u32, l244)?;
                                                            ops::i32_store(vm, 0, l246, 4u32, l245)?;
                                                            s_i32_0 = l246;
                                                        } else {
                                                            l247 = 0i32;
                                                            l248 = 0i64;
                                                            l249 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                            l250 = s_i32_0;
                                                            ops::i64_store(vm, 0, l250, 0u32, l248)?;
                                                            ops::i64_store(vm, 0, l250, 8u32, l249)?;
                                                            l251 = l250;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                                            l252 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l252, 0u32, l247)?;
                                                            ops::i32_store(vm, 0, l252, 4u32, l251)?;
                                                            s_i32_0 = l252;
                                                        }
                                                    }
                                                    l253 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l253, 0u32)?;
                                                    'blk_59: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l253, 4u32)?;
                                                            l254 = s_i32_0;
                                                            s_i32_0 = l254;
                                                        } else {
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l255 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l255, l240, host)?;
                                                    'blk_60: {
                                                        if s_i32_0 != 0 {
                                                            l241 = 1i32;
                                                            break 'blk_56;
                                                        } else {
                                                        }
                                                    }
                                                    l242 = ops::i64_add(l242, 1i64);
                                                    continue 'blk_57;
                                                    break 'blk_57;
                                                }
                                            }
                                            'blk_61: {
                                                if ops::i32_eqz(l241) != 0 {
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l26, l240, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l23, l240, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l24, l47, host)?;
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 6usize, l25, l126, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l239 = ops::i32_add(l239, 1i32);
                                        continue 'blk_54;
                                        break 'blk_54;
                                    }
                                }
                            }
                            l115 = ops::i32_add(l115, 1i32);
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                } else {
                }
            }
            l47 = ops::i64_add(l47, 1i64);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l256 = l12;
    l257 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l258 = s_i32_0;
    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
    ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
    l259 = l258;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l260 = s_i32_0;
    ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
    ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
    l261 = l260;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l262 = s_i32_0;
    ops::i32_store(vm, 0, l262, 0u32, l256)?;
    ops::i32_store8(vm, 0, l262, 4u32, l257)?;
    ops::i32_store(vm, 0, l262, 8u32, l259)?;
    ops::i32_store(vm, 0, l262, 12u32, l261)?;
    l263 = l262;
    return Ok(l263);
    }

    #[inline(never)]
    pub fn f_7a9967c0887e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l2, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l1, 47i32, host)?;
                } else {
                }
            }
            l3 = l0;
            l4 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l5 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
                    l6 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store8(vm, 0, l7, 0u32, l5)?;
                    ops::i32_store(vm, 0, l7, 4u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    l8 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    l10 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l8)?;
                    ops::i32_store(vm, 0, l11, 4u32, l10)?;
                    s_i32_0 = l11;
                }
            }
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    l13 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, l13, host)?;
                } else {
                }
            }
            l2 = ops::i64_add(l2, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_9935e3da7590(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            l4 = l3;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, 0i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 47i32, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            break 'blk_3;
                        } else {
                        }
                    }
                    l4 = ops::i64_add(l4, 1i64);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            'blk_6: {
                if ops::i64_gt_u(l4, l3) != 0 {
                    l5 = l0;
                    l6 = l3;
                    l7 = l4;
                    'blk_7: {
                        if ops::i64_le_u(l6, l7) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l7, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l8 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, l7, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l10 = s_i32_0;
                            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                            ops::i32_store(vm, 0, l10, 4u32, l9)?;
                            s_i32_0 = l10;
                        } else {
                            l11 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                            l13 = l12;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                            ops::i32_store(vm, 0, l14, 4u32, l13)?;
                            s_i32_0 = l14;
                        }
                    }
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                            l16 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l16, host)?;
                        } else {
                        }
                    }
                } else {
                }
            }
            l3 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_fbb25452354f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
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
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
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
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(ops::i64_add(l3, 1i64), l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l6, host)?;
            l7 = 1114623i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l9, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), l12, host)?;
                    l13 = 2228453i64;
                    l14 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_1;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l15, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l16)?;
            ops::i32_store(vm, 0, l20, 4u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            return Ok(l21);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l3, 2i64), host)?;
    l3 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l3, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l24, host)?;
            l25 = 1114422i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l27, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            l31 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l28)?;
            ops::i32_store(vm, 0, l32, 4u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    'blk_6: {
        if ops::i64_lt_u(ops::i64_add(l3, 1i64), l2) != 0 {
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l36, host)?;
            l37 = 1114628i64;
            l38 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_1;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l39, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l40 = 1114112i64;
                    l41 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l42 = s_i32_2;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), l42, host)?;
                    l43 = 2228452i64;
                    l44 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l45 = s_i32_1;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l45, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l3 = ops::i64_add(l3, 2i64);
            'blk_9: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    l46 = 1114112i64;
                    l47 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_2;
                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l48, host)?;
                    l49 = 1114625i64;
                    l50 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_1;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l51, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    vm.deduct_1(host)?;
    l52 = s_i32_0;
    l53 = 0i32;
    l54 = 0i32;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l53)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l3, l2) != 0 {
                    l54 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l55 = 1114112i64;
            l56 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_2;
            ops::i64_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l57, host)?;
            l58 = s_i32_0;
            l59 = 1114423i64;
            l60 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_1;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l58, l61, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    l53 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            l62 = 1114625i64;
            l63 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_1;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l58, l64, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l3, 1i64), host)?;
                    l3 = s_i64_0;
                } else {
                }
            }
            'blk_16: {
                if ops::i64_ge_u(ops::i64_add(l3, 1i64), l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l67, host)?;
                    l68 = 1114623i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l70, host)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l71 = 1114112i64;
                            l72 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l73 = s_i32_2;
                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), l73, host)?;
                            l74 = 2228452i64;
                            l75 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l76 = s_i32_1;
                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l76, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, ops::i64_add(l3, 2i64), host)?;
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                    l78 = 1114376i64;
                    l79 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l80 = s_i32_1;
                    ops::i64_store(vm, 0, l80, 0u32, l78)?;
                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l80, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_20: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l77, 16u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l81 = s_i64_0;
            'blk_21: {
                if ops::i64_ge_u(l81, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l82 = 1114112i64;
                    l83 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l84 = s_i32_2;
                    ops::i64_store(vm, 0, l84, 0u32, l82)?;
                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l81, l84, host)?;
                    l85 = 1114624i64;
                    l86 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_1;
                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l87, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l88 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
            l90 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
            l91 = s_i32_0;
            l92 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l92, l91) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l90, ops::i32_mul(l92, 4i32)), 0u32)?;
                    l93 = s_i32_0;
                    'blk_25: {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l93, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                        l94 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
                        'blk_26: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l94, 1u32)?;
                                l95 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l88, l95, host)?;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l94, 2u32)?;
                                l96 = s_i32_0;
                            }
                        }
                    }
                    l92 = ops::i32_add(l92, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l88, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l52, s_i32_1, host)?;
            l3 = ops::i64_add(l81, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l52, host)?;
    l97 = s_i32_0;
    'blk_27: {
        if l54 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l98 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            l101 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l102 = s_i32_0;
            ops::i32_store8(vm, 0, l102, 0u32, l98)?;
            ops::i32_store(vm, 0, l102, 4u32, l100)?;
            ops::i64_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            return Ok(l103);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
    l3 = s_i64_0;
    'blk_29: {
        if ops::i64_ge_u(l3, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l104 = 1114112i64;
            l105 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_2;
            ops::i64_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l106, host)?;
            l107 = 1114624i64;
            l108 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l109 = s_i32_1;
            ops::i64_store(vm, 0, l109, 0u32, l107)?;
            ops::i64_store(vm, 0, l109, 8u32, l108)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l109, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            l113 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store8(vm, 0, l114, 0u32, l110)?;
            ops::i32_store(vm, 0, l114, 4u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            return Ok(l115);
        } else {
        }
    }
    l116 = 1i32;
    l117 = l97;
    l118 = ops::i64_add(l3, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l119 = s_i32_0;
    ops::i32_store8(vm, 0, l119, 0u32, l116)?;
    ops::i32_store(vm, 0, l119, 4u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    l120 = l119;
    return Ok(l120);
    }

    #[inline(never)]
    pub fn f_d888033f3f6e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l4 = s_i32_0;
    l5 = 1114623i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l7, host)?;
    l8 = 2228453i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l10, host)?;
    l11 = 1114422i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l14 = 1114628i64;
            l15 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_1;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l16, host)?;
            l17 = 2228452i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l19, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l20 = 1114625i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l22, host)?;
        } else {
        }
    }
    l23 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l23, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_3;
            }
            'blk_5: {
                if ops::i64_gt_u(l23, 0i64) != 0 {
                    l24 = 1114625i64;
                    l25 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_1;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l26, host)?;
                } else {
                }
            }
            l27 = 1114623i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l29, host)?;
            l30 = 2228452i64;
            l31 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_1;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l32, host)?;
            l33 = l0;
            l34 = l23;
            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l35 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l33, l34, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                    s_i32_0 = l37;
                } else {
                    l38 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l38)?;
                    ops::i32_store(vm, 0, l41, 4u32, l40)?;
                    s_i32_0 = l41;
                }
            }
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    s_i32_0 = l44;
                }
            }
            l45 = s_i32_0;
            l46 = l1;
            l47 = l23;
            s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l48 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l46, l47, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                    s_i32_0 = l50;
                } else {
                    l51 = 0i32;
                    l52 = 0i64;
                    l53 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l51)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    s_i32_0 = l56;
                }
            }
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    l58 = s_i32_0;
                    s_i32_0 = l58;
                } else {
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i32_0 = l61;
                }
            }
            l62 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 1i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l63 = 0i64;
                    l64 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_1;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l62, l65, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l62, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, 2i32, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l66 = 0i64;
                            l67 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l68 = s_i32_1;
                            ops::i64_store(vm, 0, l68, 0u32, l66)?;
                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l62, l68, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l69 = 1114372i64;
                            l70 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l71 = s_i32_1;
                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l71, host)?;
                            l72 = 1114374i64;
                            l73 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l74 = s_i32_1;
                            ops::i64_store(vm, 0, l74, 0u32, l72)?;
                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l74, host)?;
                            l75 = 1114376i64;
                            vm.deduct_1(host)?;
                            l76 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l77 = s_i32_1;
                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l77, host)?;
                            l78 = 1114375i64;
                            l79 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l80 = s_i32_1;
                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l80, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l62, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
                            l81 = 1114373i64;
                            l82 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l83 = s_i32_1;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l83, host)?;
                        } else {
                            l84 = 1114376i64;
                            l85 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l86 = s_i32_1;
                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l45, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l86, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l4, s_i32_1, host)?;
                        }
                    }
                }
            }
            l87 = 1114624i64;
            l88 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_1;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l89, host)?;
            vm.deduct_1(host)?;
            l23 = ops::i64_add(l23, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l90 = 1114423i64;
    l91 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l92 = s_i32_1;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l92, host)?;
    l93 = 1114624i64;
    l94 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l95 = s_i32_1;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l95, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l4, host)?;
    l96 = s_i32_0;
    return Ok(l96);
    }

    #[inline(never)]
    pub fn f_479c389a72ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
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
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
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
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l4 = s_i32_0;
    l5 = 1i32;
    l6 = 1i32;
    l7 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
                l12 = s_i32_0;
                l13 = 1114376i64;
                l14 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l15 = s_i32_0;
                ops::i64_store(vm, 0, l15, 0u32, l13)?;
                ops::i64_store(vm, 0, l15, 8u32, l14)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l12, host)?;
                l16 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l16, host)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l18 = l17;
                        return Ok(l18);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_5: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l17, 8u32)?;
                        l19 = s_i32_1;
                        l20 = 0i64;
                        s_i32_2 = ops::i32_load(vm, 0, l19, 4u32)?;
                        s_i32_0 = l3;
                        'blk_6: {
                            if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_2)) != 0 {
                                l21 = 1i32;
                                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l19, l20, host)?;
                                l22 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l23 = s_i32_1;
                                ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                                ops::i32_store(vm, 0, l23, 4u32, l22)?;
                                s_i32_1 = l23;
                            } else {
                                l24 = 0i32;
                                l25 = 0i64;
                                l26 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l27 = s_i32_1;
                                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                                l28 = l27;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l29 = s_i32_1;
                                ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                                ops::i32_store(vm, 0, l29, 4u32, l28)?;
                                s_i32_1 = l29;
                            }
                        }
                        l30 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
                        'blk_7: {
                            if s_i32_1 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
                                l31 = s_i32_1;
                                s_i32_1 = l31;
                            } else {
                                l32 = 0i64;
                                l33 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l34 = s_i32_1;
                                ops::i64_store(vm, 0, l34, 0u32, l32)?;
                                ops::i64_store(vm, 0, l34, 8u32, l33)?;
                                s_i32_1 = l34;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        l5 = 0i32;
                        l35 = 0i64;
                        l36 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l37 = s_i32_1;
                        ops::i64_store(vm, 0, l37, 0u32, l35)?;
                        ops::i64_store(vm, 0, l37, 8u32, l36)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, l37, host)?;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l12, host)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                'blk_8: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l39 = l38;
                        return Ok(l39);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                'blk_9: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
                        l40 = s_i32_1;
                        l41 = 0i64;
                        s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                        s_i32_0 = l4;
                        'blk_10: {
                            if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_2)) != 0 {
                                l42 = 1i32;
                                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l40, l41, host)?;
                                l43 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l44 = s_i32_1;
                                ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                ops::i32_store(vm, 0, l44, 4u32, l43)?;
                                s_i32_1 = l44;
                            } else {
                                l45 = 0i32;
                                l46 = 0i64;
                                l47 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l48 = s_i32_1;
                                ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                l49 = l48;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l50 = s_i32_1;
                                ops::i32_store8(vm, 0, l50, 0u32, l45)?;
                                ops::i32_store(vm, 0, l50, 4u32, l49)?;
                                s_i32_1 = l50;
                            }
                        }
                        l51 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                        'blk_11: {
                            if s_i32_1 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l51, 4u32)?;
                                l52 = s_i32_1;
                                s_i32_1 = l52;
                            } else {
                                l53 = 0i64;
                                l54 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l55 = s_i32_1;
                                ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                s_i32_1 = l55;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        l6 = 0i32;
                        l56 = 0i64;
                        l57 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l58 = s_i32_1;
                        ops::i64_store(vm, 0, l58, 0u32, l56)?;
                        ops::i64_store(vm, 0, l58, 8u32, l57)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, l58, host)?;
                    }
                }
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l59 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
    l60 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l61 = s_i32_0;
    l62 = 0i32;
    l63 = 1i32;
    l64 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l65, 16u32, l62)?;
    ops::i32_store8(vm, 0, l65, 17u32, l63)?;
    ops::i32_store8(vm, 0, l65, 18u32, l64)?;
    l66 = l65;
    l67 = l66;
    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
    l69 = s_i32_0;
    l70 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l70, l69) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l68, ops::i32_mul(l70, 1i32)), 0u32)?;
            l71 = s_i32_0;
            'blk_14: {
                'blk_15: {
                    if l5 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l59, 1i32, l71, host)?;
                        l72 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l72, host)?;
                        l73 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l73, 4u32)?;
                        'blk_16: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l74 = l73;
                                return Ok(l74);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
                        l75 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
                        l76 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                        l77 = s_i32_0;
                        l78 = 0i32;
                        'blk_17: {
                            'blk_18: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l78, l77) != 0 {
                                    break 'blk_17;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l76, ops::i32_mul(l78, 4i32)), 0u32)?;
                                l79 = s_i32_0;
                                'blk_19: {
                                    l80 = 0i32;
                                    l81 = 0i64;
                                    'blk_20: {
                                        'blk_21: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l81, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                break 'blk_20;
                                            }
                                            l82 = l81;
                                            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                            'blk_22: {
                                                if ops::i64_lt_u(l82, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l83 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l61, l82, host)?;
                                                    l84 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l85 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                                                    ops::i32_store(vm, 0, l85, 4u32, l84)?;
                                                    s_i32_0 = l85;
                                                } else {
                                                    l86 = 0i32;
                                                    l87 = 0i64;
                                                    l88 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l89 = s_i32_0;
                                                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                                                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                                                    l90 = l89;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l91 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l91, 0u32, l86)?;
                                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                                    s_i32_0 = l91;
                                                }
                                            }
                                            l92 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                                            'blk_23: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                                                    l93 = s_i32_0;
                                                    s_i32_0 = l93;
                                                } else {
                                                    break 'blk_20;
                                                }
                                            }
                                            l94 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l94, l79, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    l80 = 1i32;
                                                    break 'blk_20;
                                                } else {
                                                }
                                            }
                                            l81 = ops::i64_add(l81, 1i64);
                                            continue 'blk_21;
                                            break 'blk_21;
                                        }
                                    }
                                    'blk_25: {
                                        if ops::i32_eqz(l80) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l61, l79, host)?;
                                        } else {
                                        }
                                    }
                                }
                                l78 = ops::i32_add(l78, 1i32);
                                continue 'blk_18;
                                break 'blk_18;
                            }
                        }
                    } else {
                    }
                }
                'blk_26: {
                    if l6 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l60, 2i32, l71, host)?;
                        l95 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l95, host)?;
                        l96 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                        l2 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
                        'blk_27: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l97 = l96;
                                return Ok(l97);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                        l98 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                        l99 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                        l100 = s_i32_0;
                        l101 = 0i32;
                        'blk_28: {
                            'blk_29: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l101, l100) != 0 {
                                    break 'blk_28;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l99, ops::i32_mul(l101, 4i32)), 0u32)?;
                                l102 = s_i32_0;
                                'blk_30: {
                                    l103 = 0i32;
                                    l104 = 0i64;
                                    'blk_31: {
                                        'blk_32: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l104, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                break 'blk_31;
                                            }
                                            l105 = l104;
                                            s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                            'blk_33: {
                                                if ops::i64_lt_u(l105, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l106 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l61, l105, host)?;
                                                    l107 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l108 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l108, 0u32, l106)?;
                                                    ops::i32_store(vm, 0, l108, 4u32, l107)?;
                                                    s_i32_0 = l108;
                                                } else {
                                                    l109 = 0i32;
                                                    l110 = 0i64;
                                                    l111 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l112 = s_i32_0;
                                                    ops::i64_store(vm, 0, l112, 0u32, l110)?;
                                                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                                    l113 = l112;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l114 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l114, 0u32, l109)?;
                                                    ops::i32_store(vm, 0, l114, 4u32, l113)?;
                                                    s_i32_0 = l114;
                                                }
                                            }
                                            l115 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
                                                    l116 = s_i32_0;
                                                    s_i32_0 = l116;
                                                } else {
                                                    break 'blk_31;
                                                }
                                            }
                                            l117 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l117, l102, host)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    l103 = 1i32;
                                                    break 'blk_31;
                                                } else {
                                                }
                                            }
                                            l104 = ops::i64_add(l104, 1i64);
                                            continue 'blk_32;
                                            break 'blk_32;
                                        }
                                    }
                                    'blk_36: {
                                        if ops::i32_eqz(l103) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l61, l102, host)?;
                                        } else {
                                        }
                                    }
                                }
                                l101 = ops::i32_add(l101, 1i32);
                                continue 'blk_29;
                                break 'blk_29;
                            }
                        }
                    } else {
                    }
                }
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l118 = s_i32_1;
                ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1, l118, 0i32, l71, host)?;
                l119 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, l119, host)?;
                l120 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                l2 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
                'blk_37: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l121 = l120;
                        return Ok(l121);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l120, 8u32)?;
                l122 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                l123 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                l124 = s_i32_0;
                l125 = 0i32;
                'blk_38: {
                    'blk_39: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l125, l124) != 0 {
                            break 'blk_38;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l123, ops::i32_mul(l125, 4i32)), 0u32)?;
                        l126 = s_i32_0;
                        'blk_40: {
                            l127 = 0i32;
                            l128 = 0i64;
                            'blk_41: {
                                'blk_42: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l128, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_41;
                                    }
                                    l129 = l128;
                                    s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    'blk_43: {
                                        if ops::i64_lt_u(l129, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l130 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l61, l129, host)?;
                                            l131 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l132 = s_i32_0;
                                            ops::i32_store8(vm, 0, l132, 0u32, l130)?;
                                            ops::i32_store(vm, 0, l132, 4u32, l131)?;
                                            s_i32_0 = l132;
                                        } else {
                                            l133 = 0i32;
                                            l134 = 0i64;
                                            l135 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l136 = s_i32_0;
                                            ops::i64_store(vm, 0, l136, 0u32, l134)?;
                                            ops::i64_store(vm, 0, l136, 8u32, l135)?;
                                            l137 = l136;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l138 = s_i32_0;
                                            ops::i32_store8(vm, 0, l138, 0u32, l133)?;
                                            ops::i32_store(vm, 0, l138, 4u32, l137)?;
                                            s_i32_0 = l138;
                                        }
                                    }
                                    l139 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l139, 0u32)?;
                                    'blk_44: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l139, 4u32)?;
                                            l140 = s_i32_0;
                                            s_i32_0 = l140;
                                        } else {
                                            break 'blk_41;
                                        }
                                    }
                                    l141 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l141, l126, host)?;
                                    'blk_45: {
                                        if s_i32_0 != 0 {
                                            l127 = 1i32;
                                            break 'blk_41;
                                        } else {
                                        }
                                    }
                                    l128 = ops::i64_add(l128, 1i64);
                                    continue 'blk_42;
                                    break 'blk_42;
                                }
                            }
                            'blk_46: {
                                if ops::i32_eqz(l127) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l61, l126, host)?;
                                } else {
                                }
                            }
                        }
                        l125 = ops::i32_add(l125, 1i32);
                        continue 'blk_39;
                        break 'blk_39;
                    }
                }
            }
            l70 = ops::i32_add(l70, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l142 = l2;
    l143 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l61, host)?;
    l144 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
    l146 = l145;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l147 = s_i32_0;
    ops::i32_store(vm, 0, l147, 0u32, l142)?;
    ops::i32_store8(vm, 0, l147, 4u32, l143)?;
    ops::i32_store(vm, 0, l147, 8u32, l144)?;
    ops::i32_store(vm, 0, l147, 12u32, l146)?;
    l148 = l147;
    return Ok(l148);
    }

    #[inline(never)]
    pub fn f_001f4118f1df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l15, host)?;
    l16 = s_i32_0;
    l17 = 1114367i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l20 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l20, l2) != 0 {
                    l21 = 0i32;
                    l22 = 0i64;
                    l23 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    l25 = l24;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l21)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    l30 = l29;
                    return Ok(l30);
                } else {
                }
            }
            l31 = 1i32;
            l32 = 1114112i64;
            l33 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_2;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l20, l34, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l35 = s_i32_0;
            l36 = ops::i64_add(l20, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l31)?;
            ops::i32_store(vm, 0, l39, 4u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    l41 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
    l42 = s_i32_0;
    l43 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l46 = s_i32_0;
    ops::i32_store8(vm, 0, l46, 0u32, l41)?;
    ops::i32_store(vm, 0, l46, 4u32, l45)?;
    l47 = l46;
    return Ok(l47);
    }

    #[inline(never)]
    pub fn f_4f53ce3bbf18_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l2 = 1114112i64;
            l3 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_2;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l4, host)?;
            l5 = 1114428i64;
            l6 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_1;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l7, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l8)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    let __t0 = l0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_4f53ce3bbf18(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4f53ce3bbf18_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a76883250b4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = ops::i64_add(l1, 1i64);
    l6 = 1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l8 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(l7, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = ops::i32_ne(l8, s_i32_1);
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
                        if ops::i64_lt_u(l5, l4) != 0 {
                            s_i32_0 = ops::i64_gt_u(l6, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l9 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eq(l9, 255i32) != 0 {
                            l5 = ops::i64_add(l5, 2i64);
                            'blk_7: {
                                if ops::i64_gt_u(l5, l4) != 0 {
                                    l5 = l4;
                                } else {
                                }
                            }
                            continue 'blk_4;
                        } else {
                        }
                    }
                    'blk_8: {
                        if ops::i32_eq(l9, l7) != 0 {
                            l6 = ops::i64_add(l6, 1i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l9, l8) != 0 {
                                    l6 = ops::i64_sub(l6, 1i64);
                                } else {
                                }
                            }
                        }
                    }
                    l5 = ops::i64_add(l5, 1i64);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l10 = l5;
            return Ok(l10);
        } else {
        }
    }
    'blk_10: {
        'blk_11: loop {
            vm.deduct_1(host)?;
            'blk_12: {
                if ops::i64_lt_u(l5, l4) != 0 {
                    s_i32_0 = ops::i64_gt_u(l6, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_10;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, s_i32_2, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l11, host)?;
            'blk_13: {
                if ops::i32_eq(s_i32_0, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                    'blk_14: {
                        if ops::i64_gt_u(l5, l4) != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l2, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, l3, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l6 = ops::i64_sub(l6, 1i64);
                        } else {
                        }
                    }
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_11;
            break 'blk_11;
        }
    }
    l12 = l5;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_bec55bd6845c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l6, 2576i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l6, 2577i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l6, 2674i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l6, 2675i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_8: {
                if ops::i32_eq(l6, 262i32) != 0 {
                    l7 = 1114374i64;
                    l8 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l9 = s_i32_2;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    l10 = 1114375i64;
                    l11 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_3;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 4usize, l0, l3, l9, l12, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l6, 2672i32) != 0 {
                    l13 = 1114422i64;
                    l14 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l15 = s_i32_2;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = 1114423i64;
                    l17 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l18 = s_i32_3;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 4usize, l0, ops::i64_add(l3, 1i64), l15, l18, host)?;
                    l3 = s_i64_0;
                    l4 = ops::i64_sub(l4, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l6, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 2679i32);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_12: {
                        if ops::i64_lt_u(l3, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            'blk_13: {
                                if ops::i32_eq(s_i32_0, 270i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
                                    l19 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                            l21 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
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
    l22 = l3;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_783d1454743e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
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
                if ops::i32_eq(l6, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_19: {
                        if ops::i32_eq(l6, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_20: {
                                if ops::i32_eq(l6, 2211i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_21: {
                                        if ops::i32_eq(l6, 2219i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_22: {
                                                if ops::i32_eq(l6, 2227i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_23: {
                                                        if ops::i32_eq(l6, 2233i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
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
                }
            }
            'blk_24: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_25: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_26: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l21 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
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
            'blk_28: {
                if ops::i32_eq(l6, 2202i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_29: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_30: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    l22 = l4;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, l22, host)?;
                                    l23 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_783d1454743e(vm, dispatch, g_map, c_map, l0, l22, l23, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l24 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l24, host)?;
                                    l4 = l23;
                                }
                            }
                            'blk_31: {
                                if ops::i64_lt_u(l4, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                                    'blk_33: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                                            l26 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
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
            vm.deduct_1(host)?;
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l27 = s_i32_0;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_f95b1a847a80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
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
    let mut l42: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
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
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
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
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l2, l3) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            l6 = 2i32;
            l7 = 0i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            l15 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l4)?;
            ops::i32_store8(vm, 0, l16, 1u32, l5)?;
            ops::i32_store8(vm, 0, l16, 2u32, l6)?;
            ops::i32_store(vm, 0, l16, 4u32, l10)?;
            ops::i32_store(vm, 0, l16, 8u32, l12)?;
            ops::i32_store(vm, 0, l16, 12u32, l14)?;
            ops::i64_store(vm, 0, l16, 16u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
        }
    }
    l18 = 1114112i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l2, l20, host)?;
    l21 = s_i32_0;
    l22 = 0i32;
    l23 = 0i32;
    l24 = 2i32;
    l26 = 0i64;
    l27 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    l25 = l28;
    l29 = 0i32;
    l30 = l2;
    l31 = 1116311i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l33, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l34 = 1116312i64;
            l35 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_1;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l36, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l37 = 1116312i64;
            l38 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_1;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l39, host)?;
            l22 = s_i32_0;
            l24 = 1i32;
            l40 = ops::i64_add(l2, 1i64);
            'blk_4: {
                if ops::i64_lt_u(l40, l3) != 0 {
                    l41 = 1114112i64;
                    l42 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l43 = s_i32_2;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l40, l43, host)?;
                    l44 = 1114428i64;
                    l45 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l46 = s_i32_1;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l46, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l40, host)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                    l49 = s_i32_0;
                    'blk_6: {
                        if ops::i32_eqz(l47) != 0 {
                            l29 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                            vm.deduct_1(host)?;
                            l25 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l49, 8u32)?;
                    l40 = s_i64_0;
                } else {
                    l50 = 0i32;
                    l51 = 0i32;
                    l52 = 2i32;
                    l53 = 0i64;
                    l54 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i64_store(vm, 0, l55, 0u32, l53)?;
                    ops::i64_store(vm, 0, l55, 8u32, l54)?;
                    l56 = l55;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    l60 = l59;
                    l61 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l50)?;
                    ops::i32_store8(vm, 0, l62, 1u32, l51)?;
                    ops::i32_store8(vm, 0, l62, 2u32, l52)?;
                    ops::i32_store(vm, 0, l62, 4u32, l56)?;
                    ops::i32_store(vm, 0, l62, 8u32, l58)?;
                    ops::i32_store(vm, 0, l62, 12u32, l60)?;
                    ops::i64_store(vm, 0, l62, 16u32, l61)?;
                    l63 = l62;
                    return Ok(l63);
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l40, host)?;
            l40 = s_i64_0;
            'blk_7: {
                if ops::i64_ge_u(l40, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l64 = 1114112i64;
                    l65 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_2;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l40, l66, host)?;
                    l67 = 1114382i64;
                    l68 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_1;
                    ops::i64_store(vm, 0, l69, 0u32, l67)?;
                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l69, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l70 = 0i32;
                    l71 = 0i32;
                    l72 = 2i32;
                    l73 = 0i64;
                    l74 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    l80 = l79;
                    l81 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l70)?;
                    ops::i32_store8(vm, 0, l82, 1u32, l71)?;
                    ops::i32_store8(vm, 0, l82, 2u32, l72)?;
                    ops::i32_store(vm, 0, l82, 4u32, l76)?;
                    ops::i32_store(vm, 0, l82, 8u32, l78)?;
                    ops::i32_store(vm, 0, l82, 12u32, l80)?;
                    ops::i64_store(vm, 0, l82, 16u32, l81)?;
                    l83 = l82;
                    return Ok(l83);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l40, host)?;
            l84 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l84, 8u32)?;
            l40 = s_i64_0;
            l85 = 1i32;
            l86 = l22;
            l87 = l24;
            'blk_9: {
                if l29 != 0 {
                    s_i32_0 = l25;
                } else {
                    l88 = 0i64;
                    l89 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    s_i32_0 = l90;
                }
            }
            l91 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            l95 = l94;
            l96 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l97 = s_i32_0;
            ops::i32_store8(vm, 0, l97, 0u32, l85)?;
            ops::i32_store8(vm, 0, l97, 1u32, l86)?;
            ops::i32_store8(vm, 0, l97, 2u32, l87)?;
            ops::i32_store(vm, 0, l97, 4u32, l91)?;
            ops::i32_store(vm, 0, l97, 8u32, l93)?;
            ops::i32_store(vm, 0, l97, 12u32, l95)?;
            ops::i64_store(vm, 0, l97, 16u32, l96)?;
            l98 = l97;
            return Ok(l98);
        } else {
        }
    }
    l99 = 1116315i64;
    l100 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l101 = s_i32_1;
    ops::i64_store(vm, 0, l101, 0u32, l99)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l101, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l102 = 1116329i64;
            l103 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_1;
            ops::i64_store(vm, 0, l104, 0u32, l102)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l104, 8u32, l103)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l104, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l105 = 1116335i64;
                    l106 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l107 = s_i32_1;
                    ops::i64_store(vm, 0, l107, 0u32, l105)?;
                    ops::i64_store(vm, 0, l107, 8u32, l106)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l107, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l108 = 1116336i64;
                            l109 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l110 = s_i32_1;
                            ops::i64_store(vm, 0, l110, 0u32, l108)?;
                            ops::i64_store(vm, 0, l110, 8u32, l109)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l110, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l111 = 1116342i64;
                                    l112 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l113 = s_i32_1;
                                    ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                    ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l113, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l114 = ops::i64_add(l2, 1i64);
            'blk_15: {
                if ops::i64_lt_u(l114, l3) != 0 {
                    vm.deduct_1(host)?;
                    l115 = 1114112i64;
                    l116 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l117 = s_i32_2;
                    ops::i64_store(vm, 0, l117, 0u32, l115)?;
                    ops::i64_store(vm, 0, l117, 8u32, l116)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l114, l117, host)?;
                    l118 = 1114629i64;
                    l119 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l120 = s_i32_1;
                    ops::i64_store(vm, 0, l120, 0u32, l118)?;
                    ops::i64_store(vm, 0, l120, 8u32, l119)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l120, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l22 = 1i32;
                        } else {
                        }
                    }
                    l114 = ops::i64_add(l114, 1i64);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l121 = 1116335i64;
            l122 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l123 = s_i32_1;
            ops::i64_store(vm, 0, l123, 0u32, l121)?;
            ops::i64_store(vm, 0, l123, 8u32, l122)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l123, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l114 = ops::i64_add(l114, 1i64);
                } else {
                }
            }
            l124 = 1116329i64;
            l125 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_1;
            ops::i64_store(vm, 0, l126, 0u32, l124)?;
            ops::i64_store(vm, 0, l126, 8u32, l125)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l126, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l127 = 1116335i64;
                    l128 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l129 = s_i32_1;
                    ops::i64_store(vm, 0, l129, 0u32, l127)?;
                    ops::i64_store(vm, 0, l129, 8u32, l128)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l129, host)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l130 = 1116336i64;
                            l131 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l132 = s_i32_1;
                            ops::i64_store(vm, 0, l132, 0u32, l130)?;
                            ops::i64_store(vm, 0, l132, 8u32, l131)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l132, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l133 = 1116342i64;
                                    l134 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l135 = s_i32_1;
                                    ops::i64_store(vm, 0, l135, 0u32, l133)?;
                                    ops::i64_store(vm, 0, l135, 8u32, l134)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l21, l135, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l24 = 0i32;
                } else {
                }
            }
            'blk_22: {
                if ops::i64_lt_u(l114, l3) != 0 {
                    l136 = 1114112i64;
                    l137 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l138 = s_i32_2;
                    ops::i64_store(vm, 0, l138, 0u32, l136)?;
                    ops::i64_store(vm, 0, l138, 8u32, l137)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l114, l138, host)?;
                    l139 = 1114428i64;
                    l140 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l141 = s_i32_1;
                    ops::i64_store(vm, 0, l141, 0u32, l139)?;
                    ops::i64_store(vm, 0, l141, 8u32, l140)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l141, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l142 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l114, host)?;
            l143 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l143, 0u32)?;
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l143, 4u32)?;
                    l144 = s_i32_0;
                    'blk_24: {
                        if ops::i32_eqz(l142) != 0 {
                            l29 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l144, 0u32)?;
                            l25 = s_i32_0;
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l144, 8u32)?;
                    l114 = s_i64_0;
                } else {
                }
            }
            l145 = 1i32;
            l146 = l22;
            l147 = l24;
            'blk_25: {
                if l29 != 0 {
                    s_i32_0 = l25;
                } else {
                    l148 = 0i64;
                    l149 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                    s_i32_0 = l150;
                }
            }
            l151 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l152 = s_i32_0;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            l153 = l152;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l154 = s_i32_0;
            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
            ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
            l155 = l154;
            l156 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l157 = s_i32_0;
            ops::i32_store8(vm, 0, l157, 0u32, l145)?;
            ops::i32_store8(vm, 0, l157, 1u32, l146)?;
            ops::i32_store8(vm, 0, l157, 2u32, l147)?;
            ops::i32_store(vm, 0, l157, 4u32, l151)?;
            ops::i32_store(vm, 0, l157, 8u32, l153)?;
            ops::i32_store(vm, 0, l157, 12u32, l155)?;
            ops::i64_store(vm, 0, l157, 16u32, l156)?;
            l158 = l157;
            return Ok(l158);
        } else {
        }
    }
    l159 = 0i32;
    l160 = 0i32;
    l161 = 2i32;
    l162 = 0i64;
    vm.deduct_1(host)?;
    l163 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i64_store(vm, 0, l164, 0u32, l162)?;
    ops::i64_store(vm, 0, l164, 8u32, l163)?;
    l165 = l164;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
    ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
    l167 = l166;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l168 = s_i32_0;
    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
    l169 = l168;
    l170 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l171 = s_i32_0;
    ops::i32_store8(vm, 0, l171, 0u32, l159)?;
    ops::i32_store8(vm, 0, l171, 1u32, l160)?;
    ops::i32_store8(vm, 0, l171, 2u32, l161)?;
    ops::i32_store(vm, 0, l171, 4u32, l165)?;
    ops::i32_store(vm, 0, l171, 8u32, l167)?;
    ops::i32_store(vm, 0, l171, 12u32, l169)?;
    ops::i64_store(vm, 0, l171, 16u32, l170)?;
    l172 = l171;
    return Ok(l172);
    }

    #[inline(never)]
    pub fn f_ae9409bd26fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i32 = 0i32;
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
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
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
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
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
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l4 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l4, 255i32) != 0 {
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
                if ops::i32_eq(l4, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l4, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l4, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l4, 250i32);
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
                if ops::i32_eq(l4, 270i32) != 0 {
                    l5 = 1114382i64;
                    l6 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l7 = s_i32_2;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    l8 = 1114383i64;
                    l9 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l10 = s_i32_3;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l7, l10, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l4, 260i32) != 0 {
                    l11 = 1114372i64;
                    l12 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l13 = s_i32_2;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    l14 = 1114373i64;
                    l15 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l16 = s_i32_3;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l13, l16, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l4, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_12;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l17 = s_i32_0;
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_14: {
                                if ops::i32_eq(l17, 204i32) != 0 {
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
                if ops::i32_eq(l4, 2203i32) != 0 {
                    l18 = ops::i64_add(l3, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l18, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l20 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                            l18 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l18, host)?;
                    l21 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l21, l2) != 0 {
                            s_i64_0 = l21;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l22 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l18, l22, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l23 = 1i32;
                            return Ok(l23);
                        } else {
                        }
                    }
                    l18 = l21;
                    'blk_19: {
                        if ops::i64_lt_u(l18, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l18, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l18, host)?;
                            l24 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                            l18 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l18, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l18, host)?;
                            l18 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l18, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l18, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 2205i32);
                                }
                            }
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l18 = ops::i64_add(l18, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l18, host)?;
                            l25 = s_i64_0;
                            'blk_25: {
                                if ops::i64_lt_u(l25, l2) != 0 {
                                    s_i64_0 = l25;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l26 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l18, l26, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l27 = 1i32;
                                    return Ok(l27);
                                } else {
                                }
                            }
                            l18 = l25;
                            'blk_27: {
                                if ops::i64_lt_u(l18, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l18, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l18, host)?;
                                    l28 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
                                    l18 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l29 = 1116315i64;
                    l30 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l31 = s_i32_2;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = 1116316i64;
                    l33 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l34 = s_i32_3;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l31, l34, host)?;
                    l3 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_29: {
                if ops::i32_eq(l4, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l4, 2200i32);
                }
            }
            'blk_30: {
                if s_i32_0 != 0 {
                    l35 = ops::i64_add(l3, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l35, host)?;
                    l36 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
                    'blk_31: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                            l37 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                            l35 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l35, host)?;
                    l38 = s_i64_0;
                    vm.deduct_1(host)?;
                    'blk_32: {
                        if ops::i64_lt_u(l38, l2) != 0 {
                            s_i64_0 = l38;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l39 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l35, l39, host)?;
                    'blk_33: {
                        if s_i32_0 != 0 {
                            l40 = 1i32;
                            return Ok(l40);
                        } else {
                        }
                    }
                    l3 = l38;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_34: {
                if ops::i32_eq(l4, 2223i32) != 0 {
                    l41 = ops::i64_add(l3, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l41, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                            l43 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                            l41 = s_i64_0;
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l41, host)?;
                    l44 = s_i64_0;
                    'blk_36: {
                        if ops::i64_lt_u(l44, l2) != 0 {
                            s_i64_0 = l44;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l45 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l0, l41, l45, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l46 = 1i32;
                            return Ok(l46);
                        } else {
                        }
                    }
                    l3 = l44;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_38: {
                if ops::i32_eq(l4, 2217i32) != 0 {
                    l47 = 1116329i64;
                    l48 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l49 = s_i32_2;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    l50 = 1116330i64;
                    l51 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l52 = s_i32_3;
                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l49, l52, host)?;
                    l53 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_39: {
                        if ops::i64_lt_u(l53, l2) != 0 {
                            s_i64_2 = l53;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l54 = 1i32;
                            return Ok(l54);
                        } else {
                        }
                    }
                    l3 = l53;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_41: {
                if ops::i32_eq(l4, 2224i32) != 0 {
                    l55 = 1116336i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l57 = s_i32_2;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = 1116337i64;
                    l59 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l60 = s_i32_3;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l57, l60, host)?;
                    l61 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_42: {
                        if ops::i64_lt_u(l61, l2) != 0 {
                            s_i64_2 = l61;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_43: {
                        if s_i32_0 != 0 {
                            l62 = 1i32;
                            return Ok(l62);
                        } else {
                        }
                    }
                    l3 = l61;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_44: {
                if ops::i32_eq(l4, 2230i32) != 0 {
                    l63 = 1116342i64;
                    l64 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l65 = s_i32_2;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = 1116343i64;
                    l67 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l68 = s_i32_3;
                    ops::i64_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l65, l68, host)?;
                    l69 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l3;
                    'blk_45: {
                        if ops::i64_lt_u(l69, l2) != 0 {
                            s_i64_2 = l69;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            l70 = 1i32;
                            return Ok(l70);
                        } else {
                        }
                    }
                    l3 = l69;
                    continue 'blk_2;
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l71 = 0i32;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_570c08eb9cbc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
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
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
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
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l6, s_i32_2, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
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
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l6, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                                break 'blk_10;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l6, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l9 = s_i32_0;
                            l6 = ops::i64_add(l6, 1i64);
                            'blk_12: {
                                if ops::i32_eq(l9, 204i32) != 0 {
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
                if ops::i32_eq(l8, 270i32) != 0 {
                    l10 = 1114382i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = 1114383i64;
                    l14 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l15 = s_i32_3;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l6, l12, l15, host)?;
                    l6 = s_i64_0;
                    l5 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l4 = 1i32;
                    l16 = 1114372i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114373i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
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
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_15: {
                if ops::i32_ne(l8, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, 0i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l4 = 1i32;
                        } else {
                        }
                    }
                    'blk_17: {
                        if ops::i32_eq(l8, 2199i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 2200i32);
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l22 = ops::i64_add(l6, 1i64);
                            'blk_19: {
                                if ops::i64_lt_u(l22, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l22, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l22, host)?;
                                    l23 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                                            l24 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l24, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l8, 2203i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l8, 2217i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l8, 2224i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l8, 2230i32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    l25 = ops::i64_add(l6, 2i64);
                                    'blk_26: {
                                        if ops::i64_lt_u(l25, l2) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l25, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l25, host)?;
                                            l26 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                                            'blk_28: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                                                    l27 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    'blk_29: {
                                        if ops::i32_eq(l8, 2223i32) != 0 {
                                            l28 = ops::i64_add(l6, 3i64);
                                            'blk_30: {
                                                if ops::i64_lt_u(l28, l2) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l28, s_i32_2, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l28, host)?;
                                                    l29 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                                                            l30 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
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
                    l5 = ops::i32_eq(l8, 6i32);
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l7, host)?;
            l31 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_33: {
                if ops::i32_ne(l31, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l31, l5, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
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
    l32 = s_i32_0;
    l33 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l32)?;
    ops::i32_store8(vm, 0, l34, 4u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_bee9cbbe507f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l2 = 1114112i64;
            l3 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_2;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
            l5 = 1116315i64;
            l6 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_1;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l7, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l0;
            return Ok(l8);
        } else {
        }
    }
    l9 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
            l11 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l9 = s_i64_0;
        } else {
            l12 = l0;
            return Ok(l12);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l9, host)?;
    l9 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l9, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            l13 = 1114112i64;
            l14 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l15, host)?;
            l16 = 1114382i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l18, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l19 = l0;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l9, host)?;
    l20 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
    l9 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l9, host)?;
            l9 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l9, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l21 = 1114112i64;
                    l22 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_2;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l23, host)?;
                    l24 = 1116317i64;
                    l25 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l26 = s_i32_1;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l26, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l9, 1i64), host)?;
            l9 = s_i64_0;
            'blk_10: {
                if ops::i64_ge_u(l9, l1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l27 = 1114112i64;
                    l28 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_2;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l29, host)?;
                    l30 = 1114382i64;
                    l31 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l32 = s_i32_1;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l32, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l33 = l0;
                    return Ok(l33);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l9, host)?;
            l34 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l34, 8u32)?;
            l9 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l9, host)?;
    l9 = s_i64_0;
    'blk_12: {
        if ops::i64_ge_u(l9, l1) != 0 {
            s_i32_0 = 1i32;
        } else {
            l35 = 1114112i64;
            l36 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_2;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l9, l37, host)?;
            l38 = 1116318i64;
            l39 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_1;
            ops::i64_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l40, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l41 = l0;
            return Ok(l41);
        } else {
        }
    }
    l42 = l9;
    l43 = l42;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            'blk_16: {
                if ops::i64_lt_u(l43, l1) != 0 {
                    l44 = 1114112i64;
                    l45 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_2;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l43, l46, host)?;
                    l47 = 1116318i64;
                    l48 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_1;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l49, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_14;
            }
            l50 = 1116318i64;
            l51 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l52 = s_i32_2;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l53 = 1116319i64;
            l54 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_3;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l43, l52, l55, host)?;
            l43 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l43, host)?;
            l43 = s_i64_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l1, host)?;
    l56 = s_i32_0;
    l57 = l0;
    l58 = 0i64;
    l59 = l42;
    'blk_17: {
        if ops::i64_le_u(l58, l59) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
            s_i32_0 = ops::i64_le_u(l59, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            l60 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l57, l58, l59, host)?;
            l61 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l62 = s_i32_0;
            ops::i32_store8(vm, 0, l62, 0u32, l60)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            s_i32_0 = l62;
        } else {
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l63)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            s_i32_0 = l66;
        }
    }
    l67 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
            l68 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l56, l68, host)?;
        } else {
        }
    }
    l69 = l0;
    l70 = l43;
    l71 = l1;
    'blk_20: {
        if ops::i64_le_u(l70, l71) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l69, 4u32)?;
            s_i32_0 = ops::i64_le_u(l71, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l72 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l69, l70, l71, host)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l72)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            s_i32_0 = l74;
        } else {
            l75 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l78 = s_i32_0;
            ops::i32_store8(vm, 0, l78, 0u32, l75)?;
            ops::i32_store(vm, 0, l78, 4u32, l77)?;
            s_i32_0 = l78;
        }
    }
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
            l80 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l56, l80, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l56, host)?;
    l81 = s_i32_0;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_ea0ab680c7cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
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
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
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
    let mut l130: i64 = 0i64;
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
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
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
    let mut l159: i64 = 0i64;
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
    let mut l180: i32 = 0i32;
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
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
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
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i64 = 0i64;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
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
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i64 = 0i64;
    let mut l257: i64 = 0i64;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i64 = 0i64;
    let mut l274: i64 = 0i64;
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
    let mut l295: i64 = 0i64;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i64 = 0i64;
    let mut l299: i64 = 0i64;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i64 = 0i64;
    let mut l308: i64 = 0i64;
    let mut l309: i32 = 0i32;
    let mut l310: i64 = 0i64;
    let mut l311: i64 = 0i64;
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
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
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
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l5 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l5, l4) != 0 {
            l6 = 0i32;
            l7 = 0i32;
            l8 = 0i32;
            l9 = 1i32;
            l10 = 0i32;
            l11 = 0i32;
            l12 = 0i32;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l33 = s_i32_0;
            ops::i32_store8(vm, 0, l33, 0u32, l7)?;
            ops::i32_store8(vm, 0, l33, 1u32, l8)?;
            ops::i32_store8(vm, 0, l33, 2u32, l9)?;
            ops::i32_store8(vm, 0, l33, 3u32, l10)?;
            ops::i32_store8(vm, 0, l33, 4u32, l11)?;
            ops::i32_store8(vm, 0, l33, 5u32, l12)?;
            ops::i32_store(vm, 0, l33, 8u32, l16)?;
            ops::i32_store(vm, 0, l33, 12u32, l18)?;
            ops::i32_store(vm, 0, l33, 16u32, l20)?;
            ops::i32_store(vm, 0, l33, 20u32, l22)?;
            ops::i32_store(vm, 0, l33, 24u32, l24)?;
            ops::i32_store(vm, 0, l33, 28u32, l26)?;
            ops::i32_store(vm, 0, l33, 32u32, l28)?;
            ops::i32_store(vm, 0, l33, 36u32, l30)?;
            ops::i32_store(vm, 0, l33, 40u32, l32)?;
            l34 = l33;
            l35 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store8(vm, 0, l36, 0u32, l6)?;
            ops::i32_store(vm, 0, l36, 4u32, l34)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_2;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l40, host)?;
    l41 = s_i32_0;
    l42 = 0i32;
    l44 = 1116305i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l43 = l46;
    l47 = 1116333i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l41, l49, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l42 = 1i32;
            l50 = 1116334i64;
            l51 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i64_store(vm, 0, l52, 0u32, l50)?;
            ops::i64_store(vm, 0, l52, 8u32, l51)?;
            l43 = l52;
        } else {
            l53 = 1116304i64;
            l54 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_1;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l41, l55, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = 0i32;
                    l57 = 0i32;
                    l58 = 0i32;
                    l59 = 1i32;
                    l60 = 0i32;
                    l61 = 0i32;
                    l62 = 0i32;
                    l63 = 0i64;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    l82 = l81;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store8(vm, 0, l83, 0u32, l57)?;
                    ops::i32_store8(vm, 0, l83, 1u32, l58)?;
                    ops::i32_store8(vm, 0, l83, 2u32, l59)?;
                    ops::i32_store8(vm, 0, l83, 3u32, l60)?;
                    ops::i32_store8(vm, 0, l83, 4u32, l61)?;
                    ops::i32_store8(vm, 0, l83, 5u32, l62)?;
                    ops::i32_store(vm, 0, l83, 8u32, l66)?;
                    ops::i32_store(vm, 0, l83, 12u32, l68)?;
                    ops::i32_store(vm, 0, l83, 16u32, l70)?;
                    ops::i32_store(vm, 0, l83, 20u32, l72)?;
                    ops::i32_store(vm, 0, l83, 24u32, l74)?;
                    ops::i32_store(vm, 0, l83, 28u32, l76)?;
                    ops::i32_store(vm, 0, l83, 32u32, l78)?;
                    ops::i32_store(vm, 0, l83, 36u32, l80)?;
                    ops::i32_store(vm, 0, l83, 40u32, l82)?;
                    l84 = l83;
                    l85 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store8(vm, 0, l86, 0u32, l56)?;
                    ops::i32_store(vm, 0, l86, 4u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    return Ok(l87);
                } else {
                }
            }
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l5, l41, l43, host)?;
    l88 = s_i64_0;
    l89 = l0;
    l90 = l5;
    l91 = l88;
    'blk_4: {
        if ops::i64_le_u(l90, l91) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l89, 4u32)?;
            s_i32_0 = ops::i64_le_u(l91, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l92 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l89, l90, l91, host)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l92)?;
            ops::i32_store(vm, 0, l94, 4u32, l93)?;
            s_i32_0 = l94;
        } else {
            l95 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l98 = s_i32_0;
            ops::i32_store8(vm, 0, l98, 0u32, l95)?;
            ops::i32_store(vm, 0, l98, 4u32, l97)?;
            s_i32_0 = l98;
        }
    }
    l99 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l99, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            l100 = s_i32_0;
            s_i32_0 = l100;
        } else {
            l101 = 0i32;
            l102 = 0i32;
            l103 = 0i32;
            l104 = 1i32;
            l105 = 0i32;
            l106 = 0i32;
            l107 = 0i32;
            l108 = 0i64;
            l109 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l110 = s_i32_0;
            ops::i64_store(vm, 0, l110, 0u32, l108)?;
            ops::i64_store(vm, 0, l110, 8u32, l109)?;
            l111 = l110;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l112 = s_i32_0;
            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
            l113 = l112;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            l117 = l116;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            l121 = l120;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            l123 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            l125 = l124;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l126 = s_i32_0;
            ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
            ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
            l127 = l126;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l128 = s_i32_0;
            ops::i32_store8(vm, 0, l128, 0u32, l102)?;
            ops::i32_store8(vm, 0, l128, 1u32, l103)?;
            ops::i32_store8(vm, 0, l128, 2u32, l104)?;
            ops::i32_store8(vm, 0, l128, 3u32, l105)?;
            ops::i32_store8(vm, 0, l128, 4u32, l106)?;
            ops::i32_store8(vm, 0, l128, 5u32, l107)?;
            ops::i32_store(vm, 0, l128, 8u32, l111)?;
            ops::i32_store(vm, 0, l128, 12u32, l113)?;
            ops::i32_store(vm, 0, l128, 16u32, l115)?;
            ops::i32_store(vm, 0, l128, 20u32, l117)?;
            ops::i32_store(vm, 0, l128, 24u32, l119)?;
            ops::i32_store(vm, 0, l128, 28u32, l121)?;
            ops::i32_store(vm, 0, l128, 32u32, l123)?;
            ops::i32_store(vm, 0, l128, 36u32, l125)?;
            ops::i32_store(vm, 0, l128, 40u32, l127)?;
            l129 = l128;
            l130 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l131 = s_i32_0;
            ops::i32_store8(vm, 0, l131, 0u32, l101)?;
            ops::i32_store(vm, 0, l131, 4u32, l129)?;
            ops::i64_store(vm, 0, l131, 8u32, l130)?;
            l132 = l131;
            return Ok(l132);
        }
    }
    l133 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l5, 1i64), host)?;
    l134 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l136 = s_i32_0;
    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
    l135 = l136;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    l137 = l138;
    'blk_7: {
        if ops::i64_lt_u(l134, l88) != 0 {
            l139 = 1114112i64;
            l140 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l141 = s_i32_2;
            ops::i64_store(vm, 0, l141, 0u32, l139)?;
            ops::i64_store(vm, 0, l141, 8u32, l140)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l141, host)?;
            l142 = 1114428i64;
            l143 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l144 = s_i32_1;
            ops::i64_store(vm, 0, l144, 0u32, l142)?;
            ops::i64_store(vm, 0, l144, 8u32, l143)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l144, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l134 = ops::i64_add(l134, 1i64);
                } else {
                    l145 = 1114112i64;
                    l146 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l147 = s_i32_2;
                    ops::i64_store(vm, 0, l147, 0u32, l145)?;
                    ops::i64_store(vm, 0, l147, 8u32, l146)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l147, host)?;
                    l148 = 1116306i64;
                    l149 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l150 = s_i32_1;
                    ops::i64_store(vm, 0, l150, 0u32, l148)?;
                    ops::i64_store(vm, 0, l150, 8u32, l149)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l150, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l134, 1i64), host)?;
                            l151 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l151, 0u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l152 = 0i32;
                                    l153 = 0i32;
                                    l154 = 0i32;
                                    l155 = 1i32;
                                    l156 = 0i32;
                                    l157 = 0i32;
                                    l158 = 0i32;
                                    l159 = 0i64;
                                    l160 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l161 = s_i32_0;
                                    ops::i64_store(vm, 0, l161, 0u32, l159)?;
                                    ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                    l162 = l161;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l163 = s_i32_0;
                                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                                    l164 = l163;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l165 = s_i32_0;
                                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                                    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                                    l166 = l165;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l167 = s_i32_0;
                                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                    l168 = l167;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l169 = s_i32_0;
                                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                                    l170 = l169;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l171 = s_i32_0;
                                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                                    l172 = l171;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l173 = s_i32_0;
                                    ops::i32_store(vm, 0, l173, 0u32, ops::i32_add(l173, 16i32))?;
                                    ops::i32_store(vm, 0, l173, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l173, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l173, 12u32, 1i32)?;
                                    l174 = l173;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l175 = s_i32_0;
                                    ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
                                    ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
                                    l176 = l175;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l177 = s_i32_0;
                                    ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                                    ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                                    l178 = l177;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l179 = s_i32_0;
                                    ops::i32_store8(vm, 0, l179, 0u32, l153)?;
                                    ops::i32_store8(vm, 0, l179, 1u32, l154)?;
                                    ops::i32_store8(vm, 0, l179, 2u32, l155)?;
                                    ops::i32_store8(vm, 0, l179, 3u32, l156)?;
                                    ops::i32_store8(vm, 0, l179, 4u32, l157)?;
                                    ops::i32_store8(vm, 0, l179, 5u32, l158)?;
                                    ops::i32_store(vm, 0, l179, 8u32, l162)?;
                                    ops::i32_store(vm, 0, l179, 12u32, l164)?;
                                    ops::i32_store(vm, 0, l179, 16u32, l166)?;
                                    ops::i32_store(vm, 0, l179, 20u32, l168)?;
                                    ops::i32_store(vm, 0, l179, 24u32, l170)?;
                                    ops::i32_store(vm, 0, l179, 28u32, l172)?;
                                    ops::i32_store(vm, 0, l179, 32u32, l174)?;
                                    ops::i32_store(vm, 0, l179, 36u32, l176)?;
                                    ops::i32_store(vm, 0, l179, 40u32, l178)?;
                                    l180 = l179;
                                    l181 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l182 = s_i32_0;
                                    ops::i32_store8(vm, 0, l182, 0u32, l152)?;
                                    ops::i32_store(vm, 0, l182, 4u32, l180)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l182, 8u32, l181)?;
                                    l183 = l182;
                                    return Ok(l183);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l151, 4u32)?;
                            l137 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l137, host)?;
                            l135 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l151, 8u32)?;
                            l134 = s_i64_0;
                        } else {
                            l184 = 0i32;
                            l185 = 0i32;
                            l186 = 0i32;
                            l187 = 1i32;
                            l188 = 0i32;
                            l189 = 0i32;
                            l190 = 0i32;
                            l191 = 0i64;
                            l192 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l193 = s_i32_0;
                            ops::i64_store(vm, 0, l193, 0u32, l191)?;
                            ops::i64_store(vm, 0, l193, 8u32, l192)?;
                            l194 = l193;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l195 = s_i32_0;
                            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
                            ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
                            l196 = l195;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l197 = s_i32_0;
                            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                            l198 = l197;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l199 = s_i32_0;
                            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
                            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
                            l200 = l199;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l201 = s_i32_0;
                            ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
                            ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
                            l202 = l201;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l203 = s_i32_0;
                            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
                            ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
                            l204 = l203;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l205 = s_i32_0;
                            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                            l206 = l205;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l207 = s_i32_0;
                            ops::i32_store(vm, 0, l207, 0u32, ops::i32_add(l207, 16i32))?;
                            ops::i32_store(vm, 0, l207, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l207, 12u32, 1i32)?;
                            l208 = l207;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l209 = s_i32_0;
                            ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
                            ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
                            l210 = l209;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l211 = s_i32_0;
                            ops::i32_store8(vm, 0, l211, 0u32, l185)?;
                            ops::i32_store8(vm, 0, l211, 1u32, l186)?;
                            ops::i32_store8(vm, 0, l211, 2u32, l187)?;
                            ops::i32_store8(vm, 0, l211, 3u32, l188)?;
                            ops::i32_store8(vm, 0, l211, 4u32, l189)?;
                            ops::i32_store8(vm, 0, l211, 5u32, l190)?;
                            ops::i32_store(vm, 0, l211, 8u32, l194)?;
                            ops::i32_store(vm, 0, l211, 12u32, l196)?;
                            ops::i32_store(vm, 0, l211, 16u32, l198)?;
                            ops::i32_store(vm, 0, l211, 20u32, l200)?;
                            ops::i32_store(vm, 0, l211, 24u32, l202)?;
                            ops::i32_store(vm, 0, l211, 28u32, l204)?;
                            ops::i32_store(vm, 0, l211, 32u32, l206)?;
                            ops::i32_store(vm, 0, l211, 36u32, l208)?;
                            ops::i32_store(vm, 0, l211, 40u32, l210)?;
                            l212 = l211;
                            l213 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l214 = s_i32_0;
                            ops::i32_store8(vm, 0, l214, 0u32, l184)?;
                            ops::i32_store(vm, 0, l214, 4u32, l212)?;
                            ops::i64_store(vm, 0, l214, 8u32, l213)?;
                            l215 = l214;
                            return Ok(l215);
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 4i64, host)?;
    l216 = s_i32_0;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l134, l88)) != 0 {
                break 'blk_11;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l134, host)?;
            l134 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l134, l88) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l217 = 1114112i64;
                    l218 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l219 = s_i32_2;
                    ops::i64_store(vm, 0, l219, 0u32, l217)?;
                    ops::i64_store(vm, 0, l219, 8u32, l218)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l219, host)?;
                    l220 = 1116307i64;
                    l221 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l222 = s_i32_1;
                    ops::i64_store(vm, 0, l222, 0u32, l220)?;
                    ops::i64_store(vm, 0, l222, 8u32, l221)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l222, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    break 'blk_11;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l134, 1i64), host)?;
            l223 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l223, 0u32)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l224 = 0i32;
                    l225 = 0i32;
                    l226 = 0i32;
                    l227 = 1i32;
                    l228 = 0i32;
                    l229 = 0i32;
                    l230 = 0i32;
                    l231 = 0i64;
                    l232 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l233 = s_i32_0;
                    ops::i64_store(vm, 0, l233, 0u32, l231)?;
                    ops::i64_store(vm, 0, l233, 8u32, l232)?;
                    l234 = l233;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l235 = s_i32_0;
                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                    l236 = l235;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l237 = s_i32_0;
                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                    ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                    l238 = l237;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l239 = s_i32_0;
                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                    ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                    l240 = l239;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l241 = s_i32_0;
                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                    l242 = l241;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l243 = s_i32_0;
                    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                    l244 = l243;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l245 = s_i32_0;
                    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
                    ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
                    l246 = l245;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l247 = s_i32_0;
                    ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
                    ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
                    l248 = l247;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l249 = s_i32_0;
                    ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                    ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                    l250 = l249;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l251 = s_i32_0;
                    ops::i32_store8(vm, 0, l251, 0u32, l225)?;
                    ops::i32_store8(vm, 0, l251, 1u32, l226)?;
                    ops::i32_store8(vm, 0, l251, 2u32, l227)?;
                    ops::i32_store8(vm, 0, l251, 3u32, l228)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l251, 4u32, l229)?;
                    ops::i32_store8(vm, 0, l251, 5u32, l230)?;
                    ops::i32_store(vm, 0, l251, 8u32, l234)?;
                    ops::i32_store(vm, 0, l251, 12u32, l236)?;
                    ops::i32_store(vm, 0, l251, 16u32, l238)?;
                    ops::i32_store(vm, 0, l251, 20u32, l240)?;
                    ops::i32_store(vm, 0, l251, 24u32, l242)?;
                    ops::i32_store(vm, 0, l251, 28u32, l244)?;
                    ops::i32_store(vm, 0, l251, 32u32, l246)?;
                    ops::i32_store(vm, 0, l251, 36u32, l248)?;
                    ops::i32_store(vm, 0, l251, 40u32, l250)?;
                    l252 = l251;
                    l253 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l254 = s_i32_0;
                    ops::i32_store8(vm, 0, l254, 0u32, l224)?;
                    ops::i32_store(vm, 0, l254, 4u32, l252)?;
                    ops::i64_store(vm, 0, l254, 8u32, l253)?;
                    l255 = l254;
                    return Ok(l255);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l223, 4u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l216, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l223, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l134 = s_i64_0;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l134, l88)) != 0 {
                        break 'blk_16;
                    }
                    l256 = 1114112i64;
                    l257 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l258 = s_i32_2;
                    ops::i64_store(vm, 0, l258, 0u32, l256)?;
                    ops::i64_store(vm, 0, l258, 8u32, l257)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l258, host)?;
                    l259 = s_i32_0;
                    l260 = 1116308i64;
                    l261 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l262 = s_i32_1;
                    ops::i64_store(vm, 0, l262, 0u32, l260)?;
                    ops::i64_store(vm, 0, l262, 8u32, l261)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l259, l262, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l134 = ops::i64_add(l134, 1i64);
                            break 'blk_16;
                        } else {
                        }
                    }
                    l263 = 1116309i64;
                    l264 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l265 = s_i32_1;
                    ops::i64_store(vm, 0, l265, 0u32, l263)?;
                    ops::i64_store(vm, 0, l265, 8u32, l264)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l259, l265, host)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l266 = 0i32;
                            l267 = 0i32;
                            l268 = 0i32;
                            l269 = 1i32;
                            l270 = 0i32;
                            l271 = 0i32;
                            l272 = 0i32;
                            l273 = 0i64;
                            l274 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l275 = s_i32_0;
                            ops::i64_store(vm, 0, l275, 0u32, l273)?;
                            ops::i64_store(vm, 0, l275, 8u32, l274)?;
                            l276 = l275;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l277 = s_i32_0;
                            ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
                            ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
                            l278 = l277;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l279 = s_i32_0;
                            ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
                            ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
                            l280 = l279;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l281 = s_i32_0;
                            ops::i32_store(vm, 0, l281, 0u32, ops::i32_add(l281, 16i32))?;
                            ops::i32_store(vm, 0, l281, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l281, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l281, 12u32, 1i32)?;
                            l282 = l281;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l283 = s_i32_0;
                            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
                            ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
                            l284 = l283;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l285 = s_i32_0;
                            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
                            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
                            l286 = l285;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l287 = s_i32_0;
                            ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
                            ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
                            l288 = l287;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l289 = s_i32_0;
                            ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                            ops::i32_store(vm, 0, l289, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l289, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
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
                            ops::i32_store8(vm, 0, l293, 0u32, l267)?;
                            ops::i32_store8(vm, 0, l293, 1u32, l268)?;
                            ops::i32_store8(vm, 0, l293, 2u32, l269)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l293, 3u32, l270)?;
                            ops::i32_store8(vm, 0, l293, 4u32, l271)?;
                            ops::i32_store8(vm, 0, l293, 5u32, l272)?;
                            ops::i32_store(vm, 0, l293, 8u32, l276)?;
                            ops::i32_store(vm, 0, l293, 12u32, l278)?;
                            ops::i32_store(vm, 0, l293, 16u32, l280)?;
                            ops::i32_store(vm, 0, l293, 20u32, l282)?;
                            ops::i32_store(vm, 0, l293, 24u32, l284)?;
                            ops::i32_store(vm, 0, l293, 28u32, l286)?;
                            ops::i32_store(vm, 0, l293, 32u32, l288)?;
                            ops::i32_store(vm, 0, l293, 36u32, l290)?;
                            ops::i32_store(vm, 0, l293, 40u32, l292)?;
                            l294 = l293;
                            l295 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l296 = s_i32_0;
                            ops::i32_store8(vm, 0, l296, 0u32, l266)?;
                            ops::i32_store(vm, 0, l296, 4u32, l294)?;
                            ops::i64_store(vm, 0, l296, 8u32, l295)?;
                            l297 = l296;
                            return Ok(l297);
                        } else {
                        }
                    }
                    l134 = ops::i64_add(l134, 1i64);
                    'blk_20: {
                        if ops::i64_ge_u(l134, l88) != 0 {
                            break 'blk_16;
                        } else {
                        }
                    }
                    l298 = 1114112i64;
                    l299 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l300 = s_i32_2;
                    ops::i64_store(vm, 0, l300, 0u32, l298)?;
                    ops::i64_store(vm, 0, l300, 8u32, l299)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l300, host)?;
                    l301 = 1114382i64;
                    l302 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l303 = s_i32_1;
                    ops::i64_store(vm, 0, l303, 0u32, l301)?;
                    ops::i64_store(vm, 0, l303, 8u32, l302)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l303, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l134, host)?;
                            l304 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l304, 8u32)?;
                            l134 = s_i64_0;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l134, host)?;
                            l305 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l305, 0u32)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l305, 4u32)?;
                                    l306 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l306, 8u32)?;
                                    l134 = s_i64_0;
                                } else {
                                    break 'blk_16;
                                }
                            }
                        }
                    }
                    'blk_23: {
                        if ops::i64_lt_u(l134, l88) != 0 {
                            l307 = 1114112i64;
                            l308 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l309 = s_i32_2;
                            ops::i64_store(vm, 0, l309, 0u32, l307)?;
                            ops::i64_store(vm, 0, l309, 8u32, l308)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l134, l309, host)?;
                            l310 = 1114428i64;
                            l311 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l312 = s_i32_1;
                            ops::i64_store(vm, 0, l312, 0u32, l310)?;
                            ops::i64_store(vm, 0, l312, 8u32, l311)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l312, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l134 = ops::i64_add(l134, 1i64);
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l134, host)?;
                                    l313 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l313, 8u32)?;
                                    l134 = s_i64_0;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            continue 'blk_12;
            break 'blk_12;
        }
    }
    vm.deduct_1(host)?;
    l314 = ops::i64_sub(l88, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 13usize, l0, l134, l314, host)?;
    l315 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l315, 0u32)?;
    l316 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 14usize, l0, ops::i64_add(l5, 1i64), l314, host)?;
    l317 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l0, l134, l314, host)?;
    l318 = s_i32_0;
    l319 = 1i32;
    l320 = l42;
    l321 = l2;
    l322 = 1i32;
    l323 = l318;
    l324 = 0i32;
    l325 = 1i32;
    l326 = 0i64;
    l327 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l328 = s_i32_0;
    ops::i64_store(vm, 0, l328, 0u32, l326)?;
    ops::i64_store(vm, 0, l328, 8u32, l327)?;
    l329 = l328;
    l330 = l135;
    l331 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l216, host)?;
    l332 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l333 = s_i32_0;
    ops::i32_store(vm, 0, l333, 0u32, ops::i32_add(l333, 16i32))?;
    ops::i32_store(vm, 0, l333, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l333, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l333, 12u32, 1i32)?;
    l334 = l333;
    l335 = l316;
    l336 = l317;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l337 = s_i32_0;
    ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
    ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
    l338 = l337;
    l339 = l133;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
    l340 = s_i32_0;
    ops::i32_store8(vm, 0, l340, 0u32, l320)?;
    ops::i32_store8(vm, 0, l340, 1u32, l321)?;
    ops::i32_store8(vm, 0, l340, 2u32, l322)?;
    ops::i32_store8(vm, 0, l340, 3u32, l323)?;
    ops::i32_store8(vm, 0, l340, 4u32, l324)?;
    ops::i32_store8(vm, 0, l340, 5u32, l325)?;
    ops::i32_store(vm, 0, l340, 8u32, l329)?;
    ops::i32_store(vm, 0, l340, 12u32, l330)?;
    ops::i32_store(vm, 0, l340, 16u32, l331)?;
    ops::i32_store(vm, 0, l340, 20u32, l332)?;
    ops::i32_store(vm, 0, l340, 24u32, l334)?;
    ops::i32_store(vm, 0, l340, 28u32, l335)?;
    ops::i32_store(vm, 0, l340, 32u32, l336)?;
    ops::i32_store(vm, 0, l340, 36u32, l338)?;
    ops::i32_store(vm, 0, l340, 40u32, l339)?;
    l341 = l340;
    l342 = l88;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l343 = s_i32_0;
    ops::i32_store8(vm, 0, l343, 0u32, l319)?;
    ops::i32_store(vm, 0, l343, 4u32, l341)?;
    ops::i64_store(vm, 0, l343, 8u32, l342)?;
    l344 = l343;
    return Ok(l344);
    }

    #[inline(never)]
    pub fn f_3b06666e1c75(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, l3)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            'blk_3: {
                if ops::i64_ge_u(l2, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 3usize, l0, l2, 1i32, 0i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    l7 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l8 = s_i32_0;
                    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
                    ops::i32_store(vm, 0, l8, 4u32, l7)?;
                    l9 = l8;
                    return Ok(l9);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l4, 8u32)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1i32;
    l17 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
    ops::i32_store(vm, 0, l18, 4u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_8b1879040661(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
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
    let mut l36: i64 = 0i64;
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
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l6, 0i64) != 0 {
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
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = 1114112i64;
    l13 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_2;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, 0i64, l14, host)?;
    l15 = s_i32_0;
    l16 = 1116304i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l18, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l19 = 1116333i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l21, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l5, 0i64, 0i32, 0i32, host)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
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
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l28 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l29 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    l33 = l32;
                    return Ok(l33);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, 1i64, host)?;
            l34 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l34, l6) != 0 {
                    l35 = 1114112i64;
                    l36 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_2;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l34, l37, host)?;
                    l38 = 1114428i64;
                    l39 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_1;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l40, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l34 = ops::i64_add(l34, 1i64);
                        } else {
                            l41 = 1114112i64;
                            l42 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l43 = s_i32_2;
                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l34, l43, host)?;
                            l44 = 1116306i64;
                            l45 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l46 = s_i32_1;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l46, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l5, ops::i64_add(l34, 1i64), host)?;
                                    l47 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                                    l34 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l48 = l34;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l34, l6)) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l5, l34, host)?;
                    l34 = s_i64_0;
                    'blk_12: {
                        if ops::i64_ge_u(l34, l6) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l49 = 1114112i64;
                            l50 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l51 = s_i32_2;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l5, l34, l51, host)?;
                            l52 = 1116307i64;
                            l53 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l54 = s_i32_1;
                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l54, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    l55 = 1116307i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = 1116308i64;
                    l59 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_3;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l5, l34, l57, l60, host)?;
                    l34 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            l61 = l5;
            l62 = l48;
            l63 = l34;
            'blk_14: {
                if ops::i64_le_u(l62, l63) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l61, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l63, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l64 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l61, l62, l63, host)?;
                    vm.deduct_1(host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l64)?;
                    ops::i32_store(vm, 0, l66, 4u32, l65)?;
                    s_i32_0 = l66;
                } else {
                    l67 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l68 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l67)?;
                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                    s_i32_0 = l70;
                }
            }
            l71 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l71, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l71, 4u32)?;
                    l72 = s_i32_0;
                    s_i32_0 = l72;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    s_i32_0 = l73;
                }
            }
            l74 = s_i32_0;
            l75 = l5;
            l76 = l34;
            l77 = ops::i64_sub(l6, 1i64);
            'blk_17: {
                if ops::i64_le_u(l76, l77) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l75, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l77, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l78 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l75, l76, l77, host)?;
                    l79 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store8(vm, 0, l80, 0u32, l78)?;
                    ops::i32_store(vm, 0, l80, 4u32, l79)?;
                    s_i32_0 = l80;
                } else {
                    l81 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    l83 = l82;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store8(vm, 0, l84, 0u32, l81)?;
                    ops::i32_store(vm, 0, l84, 4u32, l83)?;
                    s_i32_0 = l84;
                }
            }
            l85 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l85, 4u32)?;
                    l86 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l86, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l87 = s_i32_0;
                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                    ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                    s_i32_0 = l87;
                }
            }
            l88 = s_i32_0;
            l89 = l0;
            l90 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            l91 = s_i32_0;
            l92 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 3u32)?;
            l93 = s_i32_0;
            l94 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l28, 20u32)?;
            l95 = s_i32_0;
            l96 = l74;
            s_i32_0 = ops::i32_load(vm, 0, l28, 28u32)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 32u32)?;
            l98 = s_i32_0;
            l99 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, l89)?;
            ops::i32_store(vm, 0, l100, 4u32, l90)?;
            ops::i32_store8(vm, 0, l100, 8u32, l91)?;
            ops::i32_store8(vm, 0, l100, 9u32, l92)?;
            ops::i32_store8(vm, 0, l100, 10u32, l93)?;
            ops::i32_store8(vm, 0, l100, 11u32, l94)?;
            ops::i32_store(vm, 0, l100, 12u32, l95)?;
            ops::i32_store(vm, 0, l100, 16u32, l96)?;
            ops::i32_store(vm, 0, l100, 20u32, l97)?;
            ops::i32_store(vm, 0, l100, 24u32, l98)?;
            ops::i32_store(vm, 0, l100, 28u32, l99)?;
            l101 = l100;
            l102 = 1i32;
            l103 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 16u32, l103)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l106 = s_i32_0;
            ops::i32_store8(vm, 0, l106, 0u32, l102)?;
            ops::i32_store(vm, 0, l106, 4u32, l105)?;
            l107 = l106;
            return Ok(l107);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l5, 0i64, host)?;
    l108 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 0u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l109 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l110 = s_i32_0;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            l111 = l110;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l112 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l112, 0u32, l109)?;
            ops::i32_store(vm, 0, l112, 4u32, l111)?;
            l113 = l112;
            return Ok(l113);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l5, 0i64, l6, host)?;
    l114 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l114, 4u32)?;
    l115 = s_i32_0;
    'blk_21: {
        if l4 != 0 {
            s_i32_0 = ops::i32_ne(l115, l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l116 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            l118 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l119 = s_i32_0;
            ops::i32_store8(vm, 0, l119, 0u32, l116)?;
            ops::i32_store(vm, 0, l119, 4u32, l118)?;
            l120 = l119;
            return Ok(l120);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l114, 0u32)?;
    l121 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l121, l1, host)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l121, l1, host)?;
            l121 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    vm.deduct_1(host)?;
    l122 = s_i32_0;
    l123 = l0;
    l124 = l1;
    l125 = l115;
    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 1u32)?;
    l126 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l122, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l122, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l127 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 2u32)?;
    l128 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
    l130 = l129;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    l132 = l131;
    l133 = l121;
    s_i32_2 = ops::i32_load(vm, 0, l122, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l122, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l134 = s_i32_0;
    l135 = l122;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l136 = s_i32_0;
    ops::i32_store(vm, 0, l136, 0u32, l123)?;
    ops::i32_store(vm, 0, l136, 4u32, l124)?;
    ops::i32_store8(vm, 0, l136, 8u32, l125)?;
    ops::i32_store8(vm, 0, l136, 9u32, l126)?;
    ops::i32_store8(vm, 0, l136, 10u32, l127)?;
    ops::i32_store8(vm, 0, l136, 11u32, l128)?;
    ops::i32_store(vm, 0, l136, 12u32, l130)?;
    ops::i32_store(vm, 0, l136, 16u32, l132)?;
    ops::i32_store(vm, 0, l136, 20u32, l133)?;
    ops::i32_store(vm, 0, l136, 24u32, l134)?;
    ops::i32_store(vm, 0, l136, 28u32, l135)?;
    l137 = l136;
    l138 = 1i32;
    l139 = l137;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l140 = s_i32_0;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l140, 16u32, l139)?;
    l141 = l140;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l142 = s_i32_0;
    ops::i32_store8(vm, 0, l142, 0u32, l138)?;
    ops::i32_store(vm, 0, l142, 4u32, l141)?;
    l143 = l142;
    return Ok(l143);
    }

    #[inline(never)]
    pub fn f_e88298083e10(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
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
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = l0;
            return Ok(l1);
        } else {
        }
    }
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
    l5 = s_i32_0;
    l6 = 1116311i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l8, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l9 = s_i32_0;
            l10 = 1116312i64;
            l11 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l9, l12, host)?;
            l13 = l0;
            l14 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l15 = ops::i64_extend_i32_u(s_i32_0);
            'blk_3: {
                if ops::i64_le_u(l14, l15) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l15, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l16 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l13, l14, l15, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                    l24 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l9, l24, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
            l25 = s_i32_0;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l28, host)?;
            l29 = 1114630i64;
            l30 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_1;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l31, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l32 = 1116315i64;
                    l33 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_1;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l34, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l35 = 1116329i64;
                            l36 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l37 = s_i32_1;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l37, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l38 = 1116335i64;
                                    l39 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l40 = s_i32_1;
                                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l40, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l41 = 1116336i64;
                                            l42 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l43 = s_i32_1;
                                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l43, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l44 = 1116342i64;
                                                    l45 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                    l46 = s_i32_1;
                                                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l46, host)?;
                                                }
                                            }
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
    'blk_12: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l47 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l47, l5, host)?;
            l48 = 1114629i64;
            l49 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_1;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l47, l50, host)?;
            l51 = l0;
            l52 = 2i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l53 = ops::i64_extend_i32_u(s_i32_0);
            'blk_13: {
                if ops::i64_le_u(l52, l53) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l51, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l53, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l54 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l51, l52, l53, host)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    s_i32_0 = l56;
                } else {
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store8(vm, 0, l60, 0u32, l57)?;
                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                    s_i32_0 = l60;
                }
            }
            l61 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                    l62 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l47, l62, host)?;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l47, host)?;
            l63 = s_i32_0;
            return Ok(l63);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l64 = l0;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_f322e9d48b53(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_add(ops::i64_extend_i32_u(s_i32_1), 32i64)), host)?;
    l5 = s_i32_0;
    s_i32_0 = l5;
    'blk_1: {
        if l0 != 0 {
            l6 = 1116333i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_1 = l8;
        } else {
            l9 = 1116304i64;
            l10 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_1 = l11;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            l12 = 1116306i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l14, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_2;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l2, l15, 0i32, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, s_i32_1, host)?;
        } else {
            l16 = 1114428i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l18, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, l4, host)?;
    s_i32_0 = l5;
    'blk_3: {
        if l0 != 0 {
            l19 = 1116334i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_1 = l21;
        } else {
            l22 = 1116305i64;
            l23 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_1;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_1 = l24;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l25 = s_i32_0;
    return Ok(l25);
    }

}
