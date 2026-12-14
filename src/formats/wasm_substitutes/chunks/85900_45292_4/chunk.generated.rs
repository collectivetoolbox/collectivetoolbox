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

//! Generated native Rust WebAssembly substitute chunk `85900_45292_4`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_e3a9a504bbe9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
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
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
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
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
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
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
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
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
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
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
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
    let mut l214: i64 = 0i64;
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
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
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
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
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
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, 0i32, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l2, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_1;
            }
            l7 = l6;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store8(vm, 0, l10, 1u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l13, 1u32, l12)?;
                    s_i32_0 = l13;
                }
            }
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 1u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l16 = s_i32_0;
            'blk_5: {
                if l16 != 0 {
                    l6 = ops::i64_add(l6, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            l17 = l3;
            l18 = l6;
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l18, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    l20 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                    ops::i32_store(vm, 0, l21, 4u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    l24 = l23;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                }
            }
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 4i64, host)?;
            l30 = s_i32_0;
            l31 = l6;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l31, l2)) != 0 {
                        break 'blk_8;
                    }
                    l32 = l31;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                    'blk_10: {
                        if ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l33 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l4, l32, host)?;
                            l34 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l33)?;
                            ops::i32_store8(vm, 0, l35, 1u32, l34)?;
                            s_i32_0 = l35;
                        } else {
                            l36 = 0i32;
                            l37 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                            ops::i32_store8(vm, 0, l38, 1u32, l37)?;
                            s_i32_0 = l38;
                        }
                    }
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 1u32)?;
                            l40 = s_i32_0;
                            s_i32_0 = l40;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l41 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l41) != 0 {
                            l42 = l29;
                            l43 = l31;
                            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l44 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l42, l43, host)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                                    ops::i32_store8(vm, 0, l46, 1u32, l45)?;
                                    s_i32_0 = l46;
                                } else {
                                    l47 = 0i32;
                                    l48 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l49 = s_i32_0;
                                    ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                                    ops::i32_store8(vm, 0, l49, 1u32, l48)?;
                                    s_i32_0 = l49;
                                }
                            }
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 1u32)?;
                                    l51 = s_i32_0;
                                    s_i32_0 = l51;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l52 = s_i32_0;
                            l53 = l3;
                            l54 = l31;
                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                            'blk_15: {
                                if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l55 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                    s_i32_0 = l57;
                                } else {
                                    l58 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l59 = s_i32_0;
                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                    l60 = l59;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                    s_i32_0 = l61;
                                }
                            }
                            l62 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                    l63 = s_i32_0;
                                    s_i32_0 = l63;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                    s_i32_0 = l64;
                                }
                            }
                            l65 = s_i32_0;
                            l66 = l65;
                            l67 = l6;
                            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
                            'blk_17: {
                                if ops::i64_lt_u(l67, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l68 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l66, l67, host)?;
                                    l69 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                    ops::i32_store8(vm, 0, l70, 1u32, l69)?;
                                    s_i32_0 = l70;
                                } else {
                                    l71 = 0i32;
                                    l72 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                                    ops::i32_store8(vm, 0, l73, 1u32, l72)?;
                                    s_i32_0 = l73;
                                }
                            }
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 1u32)?;
                                    l75 = s_i32_0;
                                    s_i32_0 = l75;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l76 = s_i32_0;
                            'blk_19: {
                                if l52 != 0 {
                                    s_i32_0 = l76;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l77 = l31;
                                    l78 = 1i32;
                                    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
                                    'blk_21: {
                                        if ops::i64_lt_u(l77, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l4, l77, l78, host)?;
                                            l79 = 1i32;
                                            l80 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l81 = s_i32_0;
                                            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                                            ops::i32_store8(vm, 0, l81, 1u32, l80)?;
                                            s_i32_0 = l81;
                                        } else {
                                            l82 = 0i32;
                                            l83 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                            l84 = s_i32_0;
                                            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
                                            ops::i32_store8(vm, 0, l84, 1u32, l83)?;
                                            s_i32_0 = l84;
                                        }
                                    }
                                    l85 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l85, 1u32)?;
                                            l86 = s_i32_0;
                                        }
                                    }
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l30, l31, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l31 = ops::i64_add(l31, 1i64);
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l30, host)?;
            l87 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
            'blk_23: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    l88 = l0;
                    l89 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, l88, 4u32)?;
                    'blk_24: {
                        if ops::i64_lt_u(l89, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l90 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l88, l89, host)?;
                            l91 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                            ops::i32_store(vm, 0, l92, 4u32, l91)?;
                            s_i32_0 = l92;
                        } else {
                            l93 = 0i32;
                            l94 = 0i32;
                            l95 = 0i32;
                            l96 = 0i32;
                            l97 = 0i32;
                            l98 = 0i32;
                            l99 = 0i32;
                            l100 = 0i64;
                            l101 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l113 = l112;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                            ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                            ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                            l117 = l116;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l118 = s_i32_0;
                            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                            l119 = l118;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                            l120 = s_i32_0;
                            ops::i32_store8(vm, 0, l120, 0u32, l94)?;
                            ops::i32_store8(vm, 0, l120, 1u32, l95)?;
                            ops::i32_store8(vm, 0, l120, 2u32, l96)?;
                            ops::i32_store8(vm, 0, l120, 3u32, l97)?;
                            ops::i32_store8(vm, 0, l120, 4u32, l98)?;
                            ops::i32_store8(vm, 0, l120, 5u32, l99)?;
                            ops::i32_store(vm, 0, l120, 8u32, l103)?;
                            ops::i32_store(vm, 0, l120, 12u32, l105)?;
                            ops::i32_store(vm, 0, l120, 16u32, l107)?;
                            ops::i32_store(vm, 0, l120, 20u32, l109)?;
                            ops::i32_store(vm, 0, l120, 24u32, l111)?;
                            ops::i32_store(vm, 0, l120, 28u32, l113)?;
                            ops::i32_store(vm, 0, l120, 32u32, l115)?;
                            ops::i32_store(vm, 0, l120, 36u32, l117)?;
                            ops::i32_store(vm, 0, l120, 40u32, l119)?;
                            l121 = l120;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store8(vm, 0, l122, 0u32, l93)?;
                            ops::i32_store(vm, 0, l122, 4u32, l121)?;
                            s_i32_0 = l122;
                        }
                    }
                    l123 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
                            l124 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, l124, host)?;
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                    l125 = l126;
                    l127 = -1i64;
                    l128 = -1i64;
                    l129 = l87;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 0u32)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l129, 4u32)?;
                    l131 = s_i32_0;
                    l132 = 0i32;
                    'blk_26: {
                        'blk_27: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l132, l131) != 0 {
                                break 'blk_26;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l130, ops::i32_mul(l132, 8i32)), 0u32)?;
                            l133 = s_i64_0;
                            'blk_28: {
                                l134 = l0;
                                l135 = l133;
                                s_i32_1 = ops::i32_load(vm, 0, l134, 4u32)?;
                                'blk_29: {
                                    if ops::i64_lt_u(l135, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l136 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l134, l135, host)?;
                                        l137 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l138 = s_i32_0;
                                        ops::i32_store8(vm, 0, l138, 0u32, l136)?;
                                        ops::i32_store(vm, 0, l138, 4u32, l137)?;
                                        s_i32_0 = l138;
                                    } else {
                                        l139 = 0i32;
                                        l140 = 0i32;
                                        l141 = 0i32;
                                        l142 = 0i32;
                                        l143 = 0i32;
                                        l144 = 0i32;
                                        l145 = 0i32;
                                        l146 = 0i64;
                                        l147 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l148 = s_i32_0;
                                        ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                        ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                        l149 = l148;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l150 = s_i32_0;
                                        ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                                        ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                                        l151 = l150;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l152 = s_i32_0;
                                        ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                        ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                        l153 = l152;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l154 = s_i32_0;
                                        ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                                        ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                                        l155 = l154;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l156 = s_i32_0;
                                        ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                        ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                        l157 = l156;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l158 = s_i32_0;
                                        ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
                                        ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
                                        l159 = l158;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l160 = s_i32_0;
                                        ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                                        ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                                        l161 = l160;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l162 = s_i32_0;
                                        ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
                                        ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
                                        l163 = l162;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                        l164 = s_i32_0;
                                        ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                        ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                        l165 = l164;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                        l166 = s_i32_0;
                                        ops::i32_store8(vm, 0, l166, 0u32, l140)?;
                                        ops::i32_store8(vm, 0, l166, 1u32, l141)?;
                                        ops::i32_store8(vm, 0, l166, 2u32, l142)?;
                                        ops::i32_store8(vm, 0, l166, 3u32, l143)?;
                                        ops::i32_store8(vm, 0, l166, 4u32, l144)?;
                                        ops::i32_store8(vm, 0, l166, 5u32, l145)?;
                                        ops::i32_store(vm, 0, l166, 8u32, l149)?;
                                        ops::i32_store(vm, 0, l166, 12u32, l151)?;
                                        ops::i32_store(vm, 0, l166, 16u32, l153)?;
                                        ops::i32_store(vm, 0, l166, 20u32, l155)?;
                                        ops::i32_store(vm, 0, l166, 24u32, l157)?;
                                        ops::i32_store(vm, 0, l166, 28u32, l159)?;
                                        ops::i32_store(vm, 0, l166, 32u32, l161)?;
                                        ops::i32_store(vm, 0, l166, 36u32, l163)?;
                                        ops::i32_store(vm, 0, l166, 40u32, l165)?;
                                        l167 = l166;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                        l168 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l168, 0u32, l139)?;
                                        ops::i32_store(vm, 0, l168, 4u32, l167)?;
                                        s_i32_0 = l168;
                                    }
                                }
                                l169 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
                                'blk_30: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l169, 4u32)?;
                                        l170 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l170, 4u32)?;
                                        'blk_31: {
                                            if s_i32_0 != 0 {
                                                s_i32_1 = ops::i32_load(vm, 0, l170, 12u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l125, s_i32_1, host)?;
                                                l125 = s_i32_0;
                                                'blk_32: {
                                                    if ops::i64_eq(l127, -1i64) != 0 {
                                                        l127 = l133;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l170, 5u32)?;
                                        'blk_33: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i64_eq(l128, -1i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_34: {
                                            if s_i32_0 != 0 {
                                                l128 = l133;
                                            } else {
                                            }
                                        }
                                    } else {
                                    }
                                }
                            }
                            l132 = ops::i32_add(l132, 1i32);
                            continue 'blk_27;
                            break 'blk_27;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l125, 4u32)?;
                    'blk_35: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l171 = l87;
                            s_i32_0 = ops::i32_load(vm, 0, l171, 0u32)?;
                            l172 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l171, 4u32)?;
                            l173 = s_i32_0;
                            l174 = 0i32;
                            'blk_36: {
                                'blk_37: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l174, l173) != 0 {
                                        break 'blk_36;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l172, ops::i32_mul(l174, 8i32)), 0u32)?;
                                    l175 = s_i64_0;
                                    'blk_38: {
                                        l176 = l0;
                                        l177 = l175;
                                        s_i32_1 = ops::i32_load(vm, 0, l176, 4u32)?;
                                        'blk_39: {
                                            if ops::i64_lt_u(l177, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l178 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l176, l177, host)?;
                                                l179 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l180 = s_i32_0;
                                                ops::i32_store8(vm, 0, l180, 0u32, l178)?;
                                                ops::i32_store(vm, 0, l180, 4u32, l179)?;
                                                s_i32_0 = l180;
                                            } else {
                                                l181 = 0i32;
                                                l182 = 0i32;
                                                l183 = 0i32;
                                                l184 = 0i32;
                                                l185 = 0i32;
                                                l186 = 0i32;
                                                l187 = 0i32;
                                                l188 = 0i64;
                                                l189 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l190 = s_i32_0;
                                                ops::i64_store(vm, 0, l190, 0u32, l188)?;
                                                ops::i64_store(vm, 0, l190, 8u32, l189)?;
                                                l191 = l190;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l192 = s_i32_0;
                                                ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
                                                ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
                                                l193 = l192;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l194 = s_i32_0;
                                                ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
                                                ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
                                                l195 = l194;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l196 = s_i32_0;
                                                ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                                                ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                                                l197 = l196;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l198 = s_i32_0;
                                                ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                                                ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                                                l199 = l198;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l200 = s_i32_0;
                                                ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
                                                ops::i32_store(vm, 0, l200, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l200, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
                                                l201 = l200;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l202 = s_i32_0;
                                                ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
                                                ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
                                                l203 = l202;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l204 = s_i32_0;
                                                ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
                                                ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
                                                l205 = l204;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                l206 = s_i32_0;
                                                ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
                                                ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
                                                l207 = l206;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                l208 = s_i32_0;
                                                ops::i32_store8(vm, 0, l208, 0u32, l182)?;
                                                ops::i32_store8(vm, 0, l208, 1u32, l183)?;
                                                ops::i32_store8(vm, 0, l208, 2u32, l184)?;
                                                ops::i32_store8(vm, 0, l208, 3u32, l185)?;
                                                ops::i32_store8(vm, 0, l208, 4u32, l186)?;
                                                ops::i32_store8(vm, 0, l208, 5u32, l187)?;
                                                ops::i32_store(vm, 0, l208, 8u32, l191)?;
                                                ops::i32_store(vm, 0, l208, 12u32, l193)?;
                                                ops::i32_store(vm, 0, l208, 16u32, l195)?;
                                                ops::i32_store(vm, 0, l208, 20u32, l197)?;
                                                ops::i32_store(vm, 0, l208, 24u32, l199)?;
                                                ops::i32_store(vm, 0, l208, 28u32, l201)?;
                                                ops::i32_store(vm, 0, l208, 32u32, l203)?;
                                                ops::i32_store(vm, 0, l208, 36u32, l205)?;
                                                ops::i32_store(vm, 0, l208, 40u32, l207)?;
                                                l209 = l208;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                l210 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l210, 0u32, l181)?;
                                                ops::i32_store(vm, 0, l210, 4u32, l209)?;
                                                s_i32_0 = l210;
                                            }
                                        }
                                        l211 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l211, 0u32)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l211, 4u32)?;
                                                l212 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, l212, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l174 = ops::i32_add(l174, 1i32);
                                    continue 'blk_37;
                                    break 'blk_37;
                                }
                            }
                        } else {
                            'blk_41: {
                                if ops::i64_eq(l127, -1i64) != 0 {
                                    'blk_42: {
                                        if ops::i64_ne(l128, -1i64) != 0 {
                                            s_i64_0 = l128;
                                        } else {
                                            s_i64_0 = l6;
                                        }
                                    }
                                    l127 = s_i64_0;
                                } else {
                                }
                            }
                            l213 = l0;
                            l214 = l127;
                            s_i32_1 = ops::i32_load(vm, 0, l213, 4u32)?;
                            'blk_43: {
                                if ops::i64_lt_u(l214, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l215 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l213, l214, host)?;
                                    l216 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l217 = s_i32_0;
                                    ops::i32_store8(vm, 0, l217, 0u32, l215)?;
                                    ops::i32_store(vm, 0, l217, 4u32, l216)?;
                                    s_i32_0 = l217;
                                } else {
                                    l218 = 0i32;
                                    l219 = 0i32;
                                    l220 = 0i32;
                                    l221 = 0i32;
                                    l222 = 0i32;
                                    l223 = 0i32;
                                    l224 = 0i32;
                                    l225 = 0i64;
                                    l226 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l227 = s_i32_0;
                                    ops::i64_store(vm, 0, l227, 0u32, l225)?;
                                    ops::i64_store(vm, 0, l227, 8u32, l226)?;
                                    l228 = l227;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l229 = s_i32_0;
                                    ops::i32_store(vm, 0, l229, 0u32, ops::i32_add(l229, 16i32))?;
                                    ops::i32_store(vm, 0, l229, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l229, 12u32, 1i32)?;
                                    l230 = l229;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l231 = s_i32_0;
                                    ops::i32_store(vm, 0, l231, 0u32, ops::i32_add(l231, 16i32))?;
                                    ops::i32_store(vm, 0, l231, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l231, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l231, 12u32, 1i32)?;
                                    l232 = l231;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l233 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
                                    ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
                                    l234 = l233;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l235 = s_i32_0;
                                    ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
                                    ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
                                    l236 = l235;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l237 = s_i32_0;
                                    ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                                    ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                                    l238 = l237;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l239 = s_i32_0;
                                    ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                                    ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                                    l240 = l239;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l241 = s_i32_0;
                                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                                    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                                    l242 = l241;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l243 = s_i32_0;
                                    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
                                    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
                                    l244 = l243;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                    l245 = s_i32_0;
                                    ops::i32_store8(vm, 0, l245, 0u32, l219)?;
                                    ops::i32_store8(vm, 0, l245, 1u32, l220)?;
                                    ops::i32_store8(vm, 0, l245, 2u32, l221)?;
                                    ops::i32_store8(vm, 0, l245, 3u32, l222)?;
                                    ops::i32_store8(vm, 0, l245, 4u32, l223)?;
                                    ops::i32_store8(vm, 0, l245, 5u32, l224)?;
                                    ops::i32_store(vm, 0, l245, 8u32, l228)?;
                                    ops::i32_store(vm, 0, l245, 12u32, l230)?;
                                    ops::i32_store(vm, 0, l245, 16u32, l232)?;
                                    ops::i32_store(vm, 0, l245, 20u32, l234)?;
                                    ops::i32_store(vm, 0, l245, 24u32, l236)?;
                                    ops::i32_store(vm, 0, l245, 28u32, l238)?;
                                    ops::i32_store(vm, 0, l245, 32u32, l240)?;
                                    ops::i32_store(vm, 0, l245, 36u32, l242)?;
                                    ops::i32_store(vm, 0, l245, 40u32, l244)?;
                                    l246 = l245;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l247 = s_i32_0;
                                    ops::i32_store8(vm, 0, l247, 0u32, l218)?;
                                    ops::i32_store(vm, 0, l247, 4u32, l246)?;
                                    s_i32_0 = l247;
                                }
                            }
                            l248 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l248, 0u32)?;
                            'blk_44: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l248, 4u32)?;
                                    l249 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l250 = s_i32_0;
                                    l251 = l87;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                                    l252 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 4u32)?;
                                    l253 = s_i32_0;
                                    l254 = 0i32;
                                    'blk_45: {
                                        'blk_46: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l254, l253) != 0 {
                                                break 'blk_45;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l252, ops::i32_mul(l254, 8i32)), 0u32)?;
                                            l255 = s_i64_0;
                                            'blk_47: {
                                                'blk_48: {
                                                    if ops::i64_ne(l255, l127) != 0 {
                                                        l256 = l0;
                                                        l257 = l255;
                                                        s_i32_1 = ops::i32_load(vm, 0, l256, 4u32)?;
                                                        'blk_49: {
                                                            if ops::i64_lt_u(l257, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                l258 = 1i32;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l256, l257, host)?;
                                                                l259 = s_i32_0;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l260 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l260, 0u32, l258)?;
                                                                ops::i32_store(vm, 0, l260, 4u32, l259)?;
                                                                s_i32_0 = l260;
                                                            } else {
                                                                l261 = 0i32;
                                                                l262 = 0i32;
                                                                l263 = 0i32;
                                                                l264 = 0i32;
                                                                l265 = 0i32;
                                                                l266 = 0i32;
                                                                l267 = 0i32;
                                                                l268 = 0i64;
                                                                l269 = 0i64;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l270 = s_i32_0;
                                                                ops::i64_store(vm, 0, l270, 0u32, l268)?;
                                                                ops::i64_store(vm, 0, l270, 8u32, l269)?;
                                                                l271 = l270;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l272 = s_i32_0;
                                                                ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                                                                ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                                                                l273 = l272;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l274 = s_i32_0;
                                                                ops::i32_store(vm, 0, l274, 0u32, ops::i32_add(l274, 16i32))?;
                                                                ops::i32_store(vm, 0, l274, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l274, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l274, 12u32, 1i32)?;
                                                                l275 = l274;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l276 = s_i32_0;
                                                                ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
                                                                ops::i32_store(vm, 0, l276, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l276, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
                                                                l277 = l276;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l278 = s_i32_0;
                                                                ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
                                                                ops::i32_store(vm, 0, l278, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l278, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
                                                                l279 = l278;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l280 = s_i32_0;
                                                                ops::i32_store(vm, 0, l280, 0u32, ops::i32_add(l280, 16i32))?;
                                                                ops::i32_store(vm, 0, l280, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l280, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l280, 12u32, 1i32)?;
                                                                l281 = l280;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l282 = s_i32_0;
                                                                ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                                                                ops::i32_store(vm, 0, l282, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l282, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                                                                l283 = l282;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l284 = s_i32_0;
                                                                ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
                                                                ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
                                                                l285 = l284;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                                l286 = s_i32_0;
                                                                ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
                                                                ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
                                                                ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
                                                                l287 = l286;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 44i32, host)?;
                                                                l288 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l288, 0u32, l262)?;
                                                                ops::i32_store8(vm, 0, l288, 1u32, l263)?;
                                                                ops::i32_store8(vm, 0, l288, 2u32, l264)?;
                                                                ops::i32_store8(vm, 0, l288, 3u32, l265)?;
                                                                ops::i32_store8(vm, 0, l288, 4u32, l266)?;
                                                                ops::i32_store8(vm, 0, l288, 5u32, l267)?;
                                                                ops::i32_store(vm, 0, l288, 8u32, l271)?;
                                                                ops::i32_store(vm, 0, l288, 12u32, l273)?;
                                                                ops::i32_store(vm, 0, l288, 16u32, l275)?;
                                                                ops::i32_store(vm, 0, l288, 20u32, l277)?;
                                                                ops::i32_store(vm, 0, l288, 24u32, l279)?;
                                                                ops::i32_store(vm, 0, l288, 28u32, l281)?;
                                                                ops::i32_store(vm, 0, l288, 32u32, l283)?;
                                                                ops::i32_store(vm, 0, l288, 36u32, l285)?;
                                                                ops::i32_store(vm, 0, l288, 40u32, l287)?;
                                                                vm.deduct_1(host)?;
                                                                l289 = l288;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                                                l290 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l290, 0u32, l261)?;
                                                                ops::i32_store(vm, 0, l290, 4u32, l289)?;
                                                                s_i32_0 = l290;
                                                            }
                                                        }
                                                        l291 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l291, 0u32)?;
                                                        'blk_50: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l291, 4u32)?;
                                                                l292 = s_i32_0;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l250, l292, host)?;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            }
                                            l254 = ops::i32_add(l254, 1i32);
                                            continue 'blk_46;
                                            break 'blk_46;
                                        }
                                    }
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l250, host)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l249, s_i32_2, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l5, s_i32_1, host)?;
                                } else {
                                }
                            }
                        }
                    }
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l293 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l293);
    }

    #[inline(never)]
    pub fn f_33b16f4c237f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            l5 = s_i32_0;
            l6 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l8 = s_i32_0;
            l9 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l9, l8) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
                    l10 = s_i32_0;
                    'blk_4: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l10, host)?;
                        l5 = s_i32_0;
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
                    l15 = s_i32_0;
                    'blk_7: {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l15, host)?;
                        'blk_8: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l15, host)?;
                                l3 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l16 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_11: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l21, host)?;
                'blk_12: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l21, host)?;
                        l3 = s_i32_0;
                    } else {
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l22 = l3;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_c066d5d92269(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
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
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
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
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l4 = s_i32_0;
    l5 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l8, l7) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l6, ops::i32_mul(l8, 4i32)), 0u32)?;
            l9 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l4, host)?;
                l4 = s_i32_0;
            }
            l8 = ops::i32_add(l8, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l13, l12) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
            l14 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, l4, host)?;
                l4 = s_i32_0;
            }
            l13 = ops::i32_add(l13, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l15 = s_i32_0;
    l16 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l19, l18) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
            l20 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load(vm, 0, l20, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l20, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l4, host)?;
                l22 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l20, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, s_i32_2, l21, l22, host)?;
                l23 = s_i32_0;
                l24 = l20;
                l25 = l21;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l26 = s_i32_1;
                vm.memory_copy(0, 0, l26, l24, 44i32, host)?;
                ops::i32_store(vm, 0, l26, 24u32, l25)?;
                l27 = l26;
                l28 = l23;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                l29 = s_i32_1;
                vm.memory_copy(0, 0, l29, l27, 44i32, host)?;
                ops::i32_store(vm, 0, l29, 40u32, l28)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l15, l29, host)?;
            }
            l19 = ops::i32_add(l19, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l15, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l31 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64);
    'blk_10: {
        if l31 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)), host)?;
            l32 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l32, l30, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l32, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
        } else {
            s_i32_0 = l30;
        }
    }
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    l34 = ops::i64_extend_i32_u(s_i32_0);
    'blk_11: {
        if l31 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l30, l0, l33, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l33, host)?;
        }
    }
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, 0i32, l34, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l37 = s_i32_0;
    l38 = 0i64;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l38, l34)) != 0 {
                break 'blk_12;
            }
            l39 = -1i64;
            l40 = 0i64;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l40, l34)) != 0 {
                        break 'blk_14;
                    }
                    l41 = l40;
                    s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l42 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l41, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store8(vm, 0, l44, 1u32, l43)?;
                            s_i32_0 = l44;
                        } else {
                            l45 = 0i32;
                            l46 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l47, 1u32, l46)?;
                            s_i32_0 = l47;
                        }
                    }
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 1u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = l49;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l50 = s_i32_0;
                    'blk_18: {
                        if ops::i32_eqz(l50) != 0 {
                            l51 = 1i32;
                            l52 = l35;
                            l53 = l40;
                            s_i32_1 = ops::i32_load(vm, 0, l52, 4u32)?;
                            'blk_19: {
                                if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l54 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l52, l53, host)?;
                                    l55 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l56 = s_i32_0;
                                    ops::i32_store8(vm, 0, l56, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                                    s_i32_0 = l56;
                                } else {
                                    l57 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store8(vm, 0, l60, 0u32, l57)?;
                                    ops::i32_store(vm, 0, l60, 4u32, l59)?;
                                    s_i32_0 = l60;
                                }
                            }
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                    l62 = s_i32_0;
                                    l63 = l62;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
                                    l64 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                                    l65 = s_i32_0;
                                    l66 = 0i32;
                                    'blk_21: {
                                        'blk_22: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l66, l65) != 0 {
                                                break 'blk_21;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 8i32)), 0u32)?;
                                            l67 = s_i64_0;
                                            'blk_23: {
                                                l68 = l67;
                                                s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                                                'blk_24: {
                                                    if ops::i64_lt_u(l68, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l69 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l68, host)?;
                                                        l70 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l71 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                                        ops::i32_store8(vm, 0, l71, 1u32, l70)?;
                                                        s_i32_0 = l71;
                                                    } else {
                                                        l72 = 0i32;
                                                        l73 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                        l74 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l74, 0u32, l72)?;
                                                        ops::i32_store8(vm, 0, l74, 1u32, l73)?;
                                                        s_i32_0 = l74;
                                                    }
                                                }
                                                l75 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                                'blk_25: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l75, 1u32)?;
                                                        l76 = s_i32_0;
                                                        s_i32_0 = l76;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l77 = s_i32_0;
                                                'blk_26: {
                                                    if ops::i32_eqz(l77) != 0 {
                                                        l51 = 0i32;
                                                        break 'blk_21;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l66 = ops::i32_add(l66, 1i32);
                                            continue 'blk_22;
                                            break 'blk_22;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_27: {
                                if l51 != 0 {
                                    l39 = l40;
                                    break 'blk_14;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l40 = ops::i64_add(l40, 1i64);
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            'blk_28: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    l78 = 0i64;
                    'blk_29: {
                        'blk_30: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l78, l34)) != 0 {
                                break 'blk_29;
                            }
                            l79 = l78;
                            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                            'blk_31: {
                                if ops::i64_lt_u(l79, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l80 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l79, host)?;
                                    l81 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                                    ops::i32_store8(vm, 0, l82, 1u32, l81)?;
                                    s_i32_0 = l82;
                                } else {
                                    l83 = 0i32;
                                    l84 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                                    ops::i32_store8(vm, 0, l85, 1u32, l84)?;
                                    s_i32_0 = l85;
                                }
                            }
                            l86 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                            'blk_32: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l86, 1u32)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = l87;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l88 = s_i32_0;
                            l89 = l33;
                            l90 = l78;
                            s_i32_1 = ops::i32_load(vm, 0, l89, 4u32)?;
                            'blk_33: {
                                if ops::i64_lt_u(l90, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l91 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l89, l90, host)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store8(vm, 0, l93, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                                    s_i32_0 = l93;
                                } else {
                                    l94 = 0i32;
                                    l95 = 0i32;
                                    l96 = 0i32;
                                    l97 = 0i32;
                                    l98 = 0i32;
                                    l99 = 0i32;
                                    l100 = 0i32;
                                    l101 = 0i64;
                                    l102 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l103 = s_i32_0;
                                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                                    l104 = l103;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    l106 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    l108 = l107;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                    l110 = l109;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l111 = s_i32_0;
                                    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                    ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                    l112 = l111;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                                    l114 = l113;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                                    ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                                    l116 = l115;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l117 = s_i32_0;
                                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                    ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                    l118 = l117;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l119 = s_i32_0;
                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                    l120 = l119;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                    l121 = s_i32_0;
                                    ops::i32_store8(vm, 0, l121, 0u32, l95)?;
                                    ops::i32_store8(vm, 0, l121, 1u32, l96)?;
                                    ops::i32_store8(vm, 0, l121, 2u32, l97)?;
                                    ops::i32_store8(vm, 0, l121, 3u32, l98)?;
                                    ops::i32_store8(vm, 0, l121, 4u32, l99)?;
                                    ops::i32_store8(vm, 0, l121, 5u32, l100)?;
                                    ops::i32_store(vm, 0, l121, 8u32, l104)?;
                                    ops::i32_store(vm, 0, l121, 12u32, l106)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l121, 16u32, l108)?;
                                    ops::i32_store(vm, 0, l121, 20u32, l110)?;
                                    ops::i32_store(vm, 0, l121, 24u32, l112)?;
                                    ops::i32_store(vm, 0, l121, 28u32, l114)?;
                                    ops::i32_store(vm, 0, l121, 32u32, l116)?;
                                    ops::i32_store(vm, 0, l121, 36u32, l118)?;
                                    ops::i32_store(vm, 0, l121, 40u32, l120)?;
                                    l122 = l121;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                    l123 = s_i32_0;
                                    ops::i32_store8(vm, 0, l123, 0u32, l94)?;
                                    ops::i32_store(vm, 0, l123, 4u32, l122)?;
                                    s_i32_0 = l123;
                                }
                            }
                            l124 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 0u32)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                                    l125 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l125, 0u32)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l126 = s_i32_0;
                            'blk_35: {
                                if ops::i32_eqz(l88) != 0 {
                                    s_i32_0 = l126;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    l39 = l78;
                                    break 'blk_29;
                                } else {
                                }
                            }
                            l78 = ops::i64_add(l78, 1i64);
                            continue 'blk_30;
                            break 'blk_30;
                        }
                    }
                } else {
                }
            }
            'blk_37: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    l127 = 0i64;
                    'blk_38: {
                        'blk_39: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l127, l34)) != 0 {
                                break 'blk_38;
                            }
                            l128 = l127;
                            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
                            'blk_40: {
                                if ops::i64_lt_u(l128, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l129 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l128, host)?;
                                    l130 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store8(vm, 0, l131, 0u32, l129)?;
                                    ops::i32_store8(vm, 0, l131, 1u32, l130)?;
                                    s_i32_0 = l131;
                                } else {
                                    l132 = 0i32;
                                    l133 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                    l134 = s_i32_0;
                                    ops::i32_store8(vm, 0, l134, 0u32, l132)?;
                                    ops::i32_store8(vm, 0, l134, 1u32, l133)?;
                                    s_i32_0 = l134;
                                }
                            }
                            l135 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l135, 0u32)?;
                            'blk_41: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l135, 1u32)?;
                                    l136 = s_i32_0;
                                    s_i32_0 = l136;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l137 = s_i32_0;
                            'blk_42: {
                                if ops::i32_eqz(l137) != 0 {
                                    l39 = l127;
                                    break 'blk_38;
                                } else {
                                }
                            }
                            l127 = ops::i64_add(l127, 1i64);
                            continue 'blk_39;
                            break 'blk_39;
                        }
                    }
                } else {
                }
            }
            'blk_43: {
                if ops::i64_eq(l39, -1i64) != 0 {
                    break 'blk_12;
                } else {
                }
            }
            l138 = l39;
            l139 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
            'blk_44: {
                if ops::i64_lt_u(l138, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l36, l138, l139, host)?;
                    l140 = 1i32;
                    l141 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store8(vm, 0, l142, 0u32, l140)?;
                    ops::i32_store8(vm, 0, l142, 1u32, l141)?;
                    s_i32_0 = l142;
                } else {
                    l143 = 0i32;
                    l144 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l145 = s_i32_0;
                    ops::i32_store8(vm, 0, l145, 0u32, l143)?;
                    ops::i32_store8(vm, 0, l145, 1u32, l144)?;
                    s_i32_0 = l145;
                }
            }
            l146 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
            'blk_45: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 1u32)?;
                    l147 = s_i32_0;
                }
            }
            l148 = l33;
            l149 = l39;
            s_i32_1 = ops::i32_load(vm, 0, l148, 4u32)?;
            'blk_46: {
                if ops::i64_lt_u(l149, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l150 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l148, l149, host)?;
                    l151 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l152 = s_i32_0;
                    ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                    ops::i32_store(vm, 0, l152, 4u32, l151)?;
                    s_i32_0 = l152;
                } else {
                    l153 = 0i32;
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i32;
                    l157 = 0i32;
                    l158 = 0i32;
                    l159 = 0i32;
                    l160 = 0i64;
                    l161 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l162 = s_i32_0;
                    ops::i64_store(vm, 0, l162, 0u32, l160)?;
                    ops::i64_store(vm, 0, l162, 8u32, l161)?;
                    l163 = l162;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l164 = s_i32_0;
                    ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                    ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                    l165 = l164;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l166 = s_i32_0;
                    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
                    ops::i32_store(vm, 0, l166, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
                    l167 = l166;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l168 = s_i32_0;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    l169 = l168;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
                    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
                    l171 = l170;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                    l175 = l174;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                    l179 = l178;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l180 = s_i32_0;
                    ops::i32_store8(vm, 0, l180, 0u32, l154)?;
                    ops::i32_store8(vm, 0, l180, 1u32, l155)?;
                    ops::i32_store8(vm, 0, l180, 2u32, l156)?;
                    ops::i32_store8(vm, 0, l180, 3u32, l157)?;
                    ops::i32_store8(vm, 0, l180, 4u32, l158)?;
                    ops::i32_store8(vm, 0, l180, 5u32, l159)?;
                    ops::i32_store(vm, 0, l180, 8u32, l163)?;
                    ops::i32_store(vm, 0, l180, 12u32, l165)?;
                    ops::i32_store(vm, 0, l180, 16u32, l167)?;
                    ops::i32_store(vm, 0, l180, 20u32, l169)?;
                    ops::i32_store(vm, 0, l180, 24u32, l171)?;
                    ops::i32_store(vm, 0, l180, 28u32, l173)?;
                    ops::i32_store(vm, 0, l180, 32u32, l175)?;
                    ops::i32_store(vm, 0, l180, 36u32, l177)?;
                    ops::i32_store(vm, 0, l180, 40u32, l179)?;
                    l181 = l180;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l182 = s_i32_0;
                    ops::i32_store8(vm, 0, l182, 0u32, l153)?;
                    ops::i32_store(vm, 0, l182, 4u32, l181)?;
                    s_i32_0 = l182;
                }
            }
            l183 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l183, 0u32)?;
            'blk_47: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l183, 4u32)?;
                    l184 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l184, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l37, s_i32_1, host)?;
                } else {
                }
            }
            l38 = ops::i64_add(l38, 1i64);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    'blk_48: {
        if ops::i32_eqz(l31) != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l37, l2, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l37, host)?;
    l185 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l185);
    }

    #[inline(never)]
    pub fn f_ce78b5ebbb4d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    l8 = ops::i64_add(l1, 1i64);
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l7, s_i32_1) != 0 {
            'blk_2: {
                if ops::i64_lt_u(l8, l2) != 0 {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = 3i64;
        } else {
            s_i64_0 = 2i64;
        }
    }
    l12 = s_i64_0;
    l13 = ops::i64_add(l1, l12);
    'blk_4: {
        if ops::i64_gt_u(l13, l2) != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l13;
        }
    }
    l14 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_b51f009593b6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = 0i64;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l5, l2, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_6;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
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
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l10, s_i32_1);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l10, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l10, s_i32_1);
                        }
                    }
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_13: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 10usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_14: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_15: {
                if ops::i32_eq(l10, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 14usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, s_i32_2, s_i32_3, host)?;
                    l15 = s_i64_0;
                    l16 = l0;
                    l17 = l4;
                    l18 = l5;
                    'blk_16: {
                        if ops::i64_le_u(l17, l18) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l18, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l16, l17, l18, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            s_i32_0 = l21;
                        } else {
                            l22 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                            l24 = l23;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l22)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            s_i32_0 = l25;
                        }
                    }
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l27 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l27, host)?;
                        } else {
                        }
                    }
                    l28 = l0;
                    l29 = l5;
                    l30 = l15;
                    'blk_19: {
                        if ops::i64_le_u(l29, l30) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l30, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l28, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l39, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l39, 4u32)?;
                            'blk_22: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l6 = 1i32;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l40, host)?;
                        } else {
                        }
                    }
                    l4 = l15;
                    l5 = l15;
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l6) != 0 {
            l41 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l41);
        } else {
        }
    }
    l42 = l0;
    l43 = l4;
    l44 = l2;
    'blk_24: {
        if ops::i64_le_u(l43, l44) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l42, l43, l44, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        } else {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l53, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l54 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_d5383ce4afb3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l9 = l10;
    l11 = 0i32;
    l12 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                l19 = s_i32_0;
                l20 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l20, l19) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                        l21 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l21, host)?;
                            l9 = s_i32_0;
                        }
                        l20 = ops::i32_add(l20, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l16, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l16, 20u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l16, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 10u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l11 = 1i32;
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l0, host)?;
    l22 = s_i32_0;
    l23 = l2;
    l24 = 0i32;
    l25 = 1i32;
    l26 = l11;
    l27 = 1i32;
    l28 = 1i32;
    l29 = 0i64;
    l30 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    l33 = l0;
    l34 = l1;
    l35 = l9;
    l36 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l38 = s_i32_0;
    l39 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l42 = s_i32_0;
    ops::i32_store8(vm, 0, l42, 0u32, l23)?;
    ops::i32_store8(vm, 0, l42, 1u32, l24)?;
    ops::i32_store8(vm, 0, l42, 2u32, l25)?;
    ops::i32_store8(vm, 0, l42, 3u32, l26)?;
    ops::i32_store8(vm, 0, l42, 4u32, l27)?;
    ops::i32_store8(vm, 0, l42, 5u32, l28)?;
    ops::i32_store(vm, 0, l42, 8u32, l32)?;
    ops::i32_store(vm, 0, l42, 12u32, l33)?;
    ops::i32_store(vm, 0, l42, 16u32, l34)?;
    ops::i32_store(vm, 0, l42, 20u32, l35)?;
    ops::i32_store(vm, 0, l42, 24u32, l36)?;
    ops::i32_store(vm, 0, l42, 28u32, l37)?;
    ops::i32_store(vm, 0, l42, 32u32, l38)?;
    ops::i32_store(vm, 0, l42, 36u32, l39)?;
    ops::i32_store(vm, 0, l42, 40u32, l41)?;
    l43 = l42;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_db945305a864(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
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
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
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
                s_i32_0 = ops::i32_load(vm, 0, l7, 36u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                l10 = s_i32_0;
                l11 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l11, l10) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
                        l12 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 8u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
                                    l2 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l11 = ops::i32_add(l11, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 1i32;
    l14 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l13) != 0 {
                break 'blk_8;
            }
            l13 = 0i32;
            l15 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_12: {
                        s_i32_0 = ops::i32_load(vm, 0, l19, 36u32)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                        l22 = s_i32_0;
                        l23 = 0i32;
                        'blk_13: {
                            'blk_14: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l23, l22) != 0 {
                                    break 'blk_13;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                                l24 = s_i32_0;
                                'blk_15: {
                                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 10u32)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l25, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l26 = 0i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 24u32)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                            l29 = s_i32_0;
                                            l30 = 0i32;
                                            'blk_18: {
                                                'blk_19: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l30, l29) != 0 {
                                                        break 'blk_18;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                                                    l31 = s_i32_0;
                                                    'blk_20: {
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l31, host)?;
                                                        'blk_21: {
                                                            if s_i32_0 != 0 {
                                                                l26 = 1i32;
                                                                break 'blk_18;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l30 = ops::i32_add(l30, 1i32);
                                                    continue 'blk_19;
                                                    break 'blk_19;
                                                }
                                            }
                                            'blk_22: {
                                                if l26 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l25, host)?;
                                                    l2 = s_i32_0;
                                                    l13 = 1i32;
                                                    l14 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l23 = ops::i32_add(l23, 1i32);
                                continue 'blk_14;
                                break 'blk_14;
                            }
                        }
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l14) != 0 {
            l32 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l33, host)?;
    l34 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l33, host)?;
    l35 = s_i32_0;
    l36 = 0i64;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l36, l33)) != 0 {
                break 'blk_24;
            }
            l37 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
            'blk_26: {
                if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l38 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l34, l37, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l40, 1u32, l39)?;
                    s_i32_0 = l40;
                } else {
                    l41 = 0i32;
                    l42 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l43, 1u32, l42)?;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 1u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = l45;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l46 = s_i32_0;
            'blk_28: {
                if l46 != 0 {
                    l36 = ops::i64_add(l36, 1i64);
                    continue 'blk_25;
                } else {
                }
            }
            l47 = l0;
            l48 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
            'blk_29: {
                if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l47, l48, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 0i32;
                    l53 = 0i32;
                    l54 = 0i32;
                    l55 = 0i32;
                    l56 = 0i32;
                    l57 = 0i32;
                    l58 = 0i32;
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l79, 1u32, l54)?;
                    ops::i32_store8(vm, 0, l79, 2u32, l55)?;
                    ops::i32_store8(vm, 0, l79, 3u32, l56)?;
                    ops::i32_store8(vm, 0, l79, 4u32, l57)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l79, 5u32, l58)?;
                    ops::i32_store(vm, 0, l79, 8u32, l62)?;
                    ops::i32_store(vm, 0, l79, 12u32, l64)?;
                    ops::i32_store(vm, 0, l79, 16u32, l66)?;
                    ops::i32_store(vm, 0, l79, 20u32, l68)?;
                    ops::i32_store(vm, 0, l79, 24u32, l70)?;
                    ops::i32_store(vm, 0, l79, 28u32, l72)?;
                    ops::i32_store(vm, 0, l79, 32u32, l74)?;
                    ops::i32_store(vm, 0, l79, 36u32, l76)?;
                    ops::i32_store(vm, 0, l79, 40u32, l78)?;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l52)?;
                    ops::i32_store(vm, 0, l81, 4u32, l80)?;
                    s_i32_0 = l81;
                }
            }
            l82 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                    'blk_31: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                            l86 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                            l88 = s_i32_0;
                            l89 = 0i32;
                            'blk_32: {
                                'blk_33: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l89, l88) != 0 {
                                        break 'blk_32;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                                    l90 = s_i32_0;
                                    'blk_34: {
                                        s_i32_1 = ops::i32_load(vm, 0, l90, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l84 = 1i32;
                                                l91 = l90;
                                                l92 = 1i32;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 32i32, host)?;
                                                l93 = s_i32_1;
                                                vm.memory_copy(0, 0, l93, l91, 32i32, host)?;
                                                ops::i32_store8(vm, 0, l93, 8u32, l92)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l85, l93, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l85, l90, host)?;
                                            }
                                        }
                                    }
                                    l89 = ops::i32_add(l89, 1i32);
                                    continue 'blk_33;
                                    break 'blk_33;
                                }
                            }
                            l94 = l83;
                            l95 = l84;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                            l96 = s_i32_1;
                            vm.memory_copy(0, 0, l96, l94, 44i32, host)?;
                            ops::i32_store8(vm, 0, l96, 0u32, l95)?;
                            l97 = l96;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l85, host)?;
                            l98 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                            l99 = s_i32_1;
                            vm.memory_copy(0, 0, l99, l97, 44i32, host)?;
                            ops::i32_store(vm, 0, l99, 36u32, l98)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l99, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l83, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                                    l102 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
                                    l103 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
                                    l104 = s_i32_0;
                                    l105 = 0i32;
                                    'blk_37: {
                                        'blk_38: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l105, l104) != 0 {
                                                break 'blk_37;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l103, ops::i32_mul(l105, 4i32)), 0u32)?;
                                            l106 = s_i32_0;
                                            'blk_39: {
                                                s_i32_1 = ops::i32_load(vm, 0, l106, 4u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
                                                'blk_40: {
                                                    if s_i32_0 != 0 {
                                                        l107 = l106;
                                                        l108 = 1i32;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 32i32, host)?;
                                                        l109 = s_i32_1;
                                                        vm.memory_copy(0, 0, l109, l107, 32i32, host)?;
                                                        ops::i32_store8(vm, 0, l109, 8u32, l108)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l101, l109, host)?;
                                                    } else {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l100, l106, host)?;
                                                    }
                                                }
                                            }
                                            l105 = ops::i32_add(l105, 1i32);
                                            continue 'blk_38;
                                            break 'blk_38;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                                    'blk_41: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l83, host)?;
                                        } else {
                                            l110 = ops::i64_add(l36, 1i64);
                                            'blk_42: {
                                                'blk_43: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l110, l33)) != 0 {
                                                        break 'blk_42;
                                                    }
                                                    l111 = l0;
                                                    l112 = l110;
                                                    s_i32_1 = ops::i32_load(vm, 0, l111, 4u32)?;
                                                    'blk_44: {
                                                        if ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l113 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l111, l112, host)?;
                                                            l114 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l115 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l115, 0u32, l113)?;
                                                            ops::i32_store(vm, 0, l115, 4u32, l114)?;
                                                            s_i32_0 = l115;
                                                        } else {
                                                            l116 = 0i32;
                                                            l117 = 0i32;
                                                            l118 = 0i32;
                                                            l119 = 0i32;
                                                            l120 = 0i32;
                                                            l121 = 0i32;
                                                            l122 = 0i32;
                                                            l123 = 0i64;
                                                            l124 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l125 = s_i32_0;
                                                            ops::i64_store(vm, 0, l125, 0u32, l123)?;
                                                            ops::i64_store(vm, 0, l125, 8u32, l124)?;
                                                            l126 = l125;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l127 = s_i32_0;
                                                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                                                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                                                            l128 = l127;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l129 = s_i32_0;
                                                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                            l130 = l129;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l131 = s_i32_0;
                                                            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                                            ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                                            l132 = l131;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l133 = s_i32_0;
                                                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                            l134 = l133;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l135 = s_i32_0;
                                                            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                                            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                                            l136 = l135;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l137 = s_i32_0;
                                                            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                                            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                                            l138 = l137;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l139 = s_i32_0;
                                                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                                            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                                            l140 = l139;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l141 = s_i32_0;
                                                            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                                                            ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                                                            l142 = l141;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                                            l143 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l143, 0u32, l117)?;
                                                            ops::i32_store8(vm, 0, l143, 1u32, l118)?;
                                                            ops::i32_store8(vm, 0, l143, 2u32, l119)?;
                                                            ops::i32_store8(vm, 0, l143, 3u32, l120)?;
                                                            ops::i32_store8(vm, 0, l143, 4u32, l121)?;
                                                            ops::i32_store8(vm, 0, l143, 5u32, l122)?;
                                                            ops::i32_store(vm, 0, l143, 8u32, l126)?;
                                                            ops::i32_store(vm, 0, l143, 12u32, l128)?;
                                                            ops::i32_store(vm, 0, l143, 16u32, l130)?;
                                                            ops::i32_store(vm, 0, l143, 20u32, l132)?;
                                                            ops::i32_store(vm, 0, l143, 24u32, l134)?;
                                                            ops::i32_store(vm, 0, l143, 28u32, l136)?;
                                                            ops::i32_store(vm, 0, l143, 32u32, l138)?;
                                                            ops::i32_store(vm, 0, l143, 36u32, l140)?;
                                                            ops::i32_store(vm, 0, l143, 40u32, l142)?;
                                                            l144 = l143;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l145 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l145, 0u32, l116)?;
                                                            ops::i32_store(vm, 0, l145, 4u32, l144)?;
                                                            s_i32_0 = l145;
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    l146 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
                                                            l147 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l147, 4u32)?;
                                                            'blk_46: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
                                                                    'blk_47: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l147, 12u32)?;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_48: {
                                                                if s_i32_0 != 0 {
                                                                    l148 = l110;
                                                                    l149 = 1i32;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
                                                                    'blk_49: {
                                                                        if ops::i64_lt_u(l148, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 12usize, l34, l148, l149, host)?;
                                                                            l150 = 1i32;
                                                                            l151 = 0i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                                            l152 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                                                                            ops::i32_store8(vm, 0, l152, 1u32, l151)?;
                                                                            s_i32_0 = l152;
                                                                        } else {
                                                                            l153 = 0i32;
                                                                            l154 = 2i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                                            l155 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                            ops::i32_store8(vm, 0, l155, 1u32, l154)?;
                                                                            s_i32_0 = l155;
                                                                        }
                                                                    }
                                                                    l156 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
                                                                    'blk_50: {
                                                                        if s_i32_0 != 0 {
                                                                        } else {
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 1u32)?;
                                                                            l157 = s_i32_0;
                                                                        }
                                                                    }
                                                                    s_i32_1 = ops::i32_load(vm, 0, l147, 36u32)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l101, s_i32_1, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    l110 = ops::i64_add(l110, 1i64);
                                                    continue 'blk_43;
                                                    break 'blk_43;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                            'blk_51: {
                                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l83, 16u32)?;
                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l100, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_1, s_i32_2, 0i32, s_i32_4, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l83, 16u32)?;
                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l101, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_1, s_i32_2, 1i32, s_i32_4, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, s_i32_1, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l36 = ops::i64_add(l36, 1i64);
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l35, host)?;
    l158 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l158);
    }

    #[inline(never)]
    pub fn f_8a62801780fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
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
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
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
    let mut l83: i64 = 0i64;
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
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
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
    let mut l159: i64 = 0i64;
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
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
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
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l5, 1i64);
    l9 = 0i32;
    l10 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l4)) != 0 {
                break 'blk_2;
            }
            l11 = l6;
            l12 = l10;
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                    ops::i32_store(vm, 0, l15, 4u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    l18 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                    l21 = s_i32_0;
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                    l24 = s_i32_0;
                    l25 = 0i32;
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l25, l24) != 0 {
                                break 'blk_6;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 8i32)), 0u32)?;
                            l26 = s_i64_0;
                            'blk_8: {
                                'blk_9: {
                                    if ops::i64_eq(l26, l8) != 0 {
                                        l9 = 1i32;
                                        break 'blk_6;
                                    } else {
                                    }
                                }
                            }
                            l25 = ops::i32_add(l25, 1i32);
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                } else {
                }
            }
            'blk_10: {
                if l9 != 0 {
                    break 'blk_2;
                } else {
                }
            }
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l5, host)?;
    l27 = s_i32_0;
    l28 = 0i64;
    'blk_11: {
        'blk_12: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l28, l5)) != 0 {
                break 'blk_11;
            }
            'blk_13: {
                if ops::i64_lt_u(l28, l4) != 0 {
                    l29 = l6;
                    l30 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l31 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        } else {
                            l34 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                            s_i32_0 = l37;
                        }
                    }
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                            l39 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l39, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_1;
                            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, l40, host)?;
                        }
                    }
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, 0i32, l5, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 8i64, host)?;
                    l42 = s_i32_0;
                    l43 = l2;
                    l44 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                    'blk_16: {
                        if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l43, l44, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store(vm, 0, l47, 4u32, l46)?;
                            s_i32_0 = l47;
                        } else {
                            l48 = 0i32;
                            l49 = 0i32;
                            l50 = 0i32;
                            l51 = 0i32;
                            l52 = 0i32;
                            l53 = 0i32;
                            l54 = 0i32;
                            l55 = 0i64;
                            l56 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            l60 = l59;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                            ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                            l64 = l63;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            l68 = l67;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            l70 = l69;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                            l72 = l71;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                            l74 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l75 = s_i32_0;
                            ops::i32_store8(vm, 0, l75, 0u32, l49)?;
                            ops::i32_store8(vm, 0, l75, 1u32, l50)?;
                            ops::i32_store8(vm, 0, l75, 2u32, l51)?;
                            ops::i32_store8(vm, 0, l75, 3u32, l52)?;
                            ops::i32_store8(vm, 0, l75, 4u32, l53)?;
                            ops::i32_store8(vm, 0, l75, 5u32, l54)?;
                            ops::i32_store(vm, 0, l75, 8u32, l58)?;
                            ops::i32_store(vm, 0, l75, 12u32, l60)?;
                            ops::i32_store(vm, 0, l75, 16u32, l62)?;
                            ops::i32_store(vm, 0, l75, 20u32, l64)?;
                            ops::i32_store(vm, 0, l75, 24u32, l66)?;
                            ops::i32_store(vm, 0, l75, 28u32, l68)?;
                            ops::i32_store(vm, 0, l75, 32u32, l70)?;
                            ops::i32_store(vm, 0, l75, 36u32, l72)?;
                            ops::i32_store(vm, 0, l75, 40u32, l74)?;
                            vm.deduct_1(host)?;
                            l76 = l75;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l48)?;
                            ops::i32_store(vm, 0, l77, 4u32, l76)?;
                            s_i32_0 = l77;
                        }
                    }
                    l78 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            s_i32_0 = l80;
                        }
                    }
                    l81 = s_i32_0;
                    l82 = l2;
                    l83 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                    'blk_18: {
                        if ops::i64_lt_u(l83, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l84 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l82, l83, host)?;
                            l85 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l84)?;
                            ops::i32_store(vm, 0, l86, 4u32, l85)?;
                            s_i32_0 = l86;
                        } else {
                            l87 = 0i32;
                            l88 = 0i32;
                            l89 = 0i32;
                            l90 = 0i32;
                            l91 = 0i32;
                            l92 = 0i32;
                            l93 = 0i32;
                            l94 = 0i64;
                            l95 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i64_store(vm, 0, l96, 0u32, l94)?;
                            ops::i64_store(vm, 0, l96, 8u32, l95)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            l103 = l102;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
                            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
                            l105 = l104;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l106 = s_i32_0;
                            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                            l107 = l106;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                            l109 = l108;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l110 = s_i32_0;
                            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                            ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                            l111 = l110;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l112 = s_i32_0;
                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                            l113 = l112;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                            l114 = s_i32_0;
                            ops::i32_store8(vm, 0, l114, 0u32, l88)?;
                            ops::i32_store8(vm, 0, l114, 1u32, l89)?;
                            ops::i32_store8(vm, 0, l114, 2u32, l90)?;
                            ops::i32_store8(vm, 0, l114, 3u32, l91)?;
                            ops::i32_store8(vm, 0, l114, 4u32, l92)?;
                            ops::i32_store8(vm, 0, l114, 5u32, l93)?;
                            ops::i32_store(vm, 0, l114, 8u32, l97)?;
                            ops::i32_store(vm, 0, l114, 12u32, l99)?;
                            ops::i32_store(vm, 0, l114, 16u32, l101)?;
                            ops::i32_store(vm, 0, l114, 20u32, l103)?;
                            ops::i32_store(vm, 0, l114, 24u32, l105)?;
                            ops::i32_store(vm, 0, l114, 28u32, l107)?;
                            ops::i32_store(vm, 0, l114, 32u32, l109)?;
                            ops::i32_store(vm, 0, l114, 36u32, l111)?;
                            ops::i32_store(vm, 0, l114, 40u32, l113)?;
                            l115 = l114;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l116 = s_i32_0;
                            ops::i32_store8(vm, 0, l116, 0u32, l87)?;
                            ops::i32_store(vm, 0, l116, 4u32, l115)?;
                            s_i32_0 = l116;
                        }
                    }
                    l117 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l117, 0u32)?;
                    'blk_19: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                            l118 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l118, 32u32)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            s_i32_0 = l119;
                        }
                    }
                    l120 = s_i32_0;
                    l121 = l6;
                    l122 = l28;
                    s_i32_1 = ops::i32_load(vm, 0, l121, 4u32)?;
                    'blk_20: {
                        if ops::i64_lt_u(l122, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l123 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l121, l122, host)?;
                            l124 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        } else {
                            l126 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            l128 = l127;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store8(vm, 0, l129, 0u32, l126)?;
                            ops::i32_store(vm, 0, l129, 4u32, l128)?;
                            s_i32_0 = l129;
                        }
                    }
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l130, 4u32)?;
                            l131 = s_i32_0;
                            l132 = l131;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                            l134 = s_i32_0;
                            l135 = 0i32;
                            'blk_22: {
                                'blk_23: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l135, l134) != 0 {
                                        break 'blk_22;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l133, ops::i32_mul(l135, 8i32)), 0u32)?;
                                    l136 = s_i64_0;
                                    'blk_24: {
                                        s_i32_0 = dispatch.call_p_i32_i64_i64_i32_i32_i64_ret_i32(vm, c_map, 8usize, l2, l4, l28, l81, l120, l136, host)?;
                                        'blk_25: {
                                            if s_i32_0 != 0 {
                                                l137 = l136;
                                                l138 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                'blk_26: {
                                                    if ops::i64_lt_u(l137, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l137, l138, host)?;
                                                        l139 = 1i32;
                                                        l140 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l141 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l141, 0u32, l139)?;
                                                        ops::i32_store8(vm, 0, l141, 1u32, l140)?;
                                                        s_i32_0 = l141;
                                                    } else {
                                                        l142 = 0i32;
                                                        l143 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                        l144 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l144, 0u32, l142)?;
                                                        ops::i32_store8(vm, 0, l144, 1u32, l143)?;
                                                        s_i32_0 = l144;
                                                    }
                                                }
                                                l145 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l145, 0u32)?;
                                                'blk_27: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l145, 1u32)?;
                                                        l146 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l136, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l135 = ops::i32_add(l135, 1i32);
                                    continue 'blk_23;
                                    break 'blk_23;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l147 = l4;
                            'blk_29: {
                                'blk_30: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l147, l28)) != 0 {
                                        break 'blk_29;
                                    }
                                    l148 = l147;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_31: {
                                        if ops::i64_lt_u(l148, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l149 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l41, l148, host)?;
                                            l150 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l151 = s_i32_0;
                                            ops::i32_store8(vm, 0, l151, 0u32, l149)?;
                                            ops::i32_store8(vm, 0, l151, 1u32, l150)?;
                                            s_i32_0 = l151;
                                        } else {
                                            l152 = 0i32;
                                            l153 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l154 = s_i32_0;
                                            ops::i32_store8(vm, 0, l154, 0u32, l152)?;
                                            ops::i32_store8(vm, 0, l154, 1u32, l153)?;
                                            s_i32_0 = l154;
                                        }
                                    }
                                    l155 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
                                    'blk_32: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 1u32)?;
                                            l156 = s_i32_0;
                                            s_i32_0 = l156;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l157 = s_i32_0;
                                    'blk_33: {
                                        if ops::i32_eqz(l157) != 0 {
                                            l158 = l2;
                                            l159 = l147;
                                            s_i32_1 = ops::i32_load(vm, 0, l158, 4u32)?;
                                            'blk_34: {
                                                if ops::i64_lt_u(l159, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l160 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l158, l159, host)?;
                                                    l161 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l162 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l162, 0u32, l160)?;
                                                    ops::i32_store(vm, 0, l162, 4u32, l161)?;
                                                    s_i32_0 = l162;
                                                } else {
                                                    l163 = 0i32;
                                                    l164 = 0i32;
                                                    l165 = 0i32;
                                                    l166 = 0i32;
                                                    l167 = 0i32;
                                                    l168 = 0i32;
                                                    l169 = 0i32;
                                                    l170 = 0i64;
                                                    l171 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l172 = s_i32_0;
                                                    ops::i64_store(vm, 0, l172, 0u32, l170)?;
                                                    ops::i64_store(vm, 0, l172, 8u32, l171)?;
                                                    l173 = l172;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l174 = s_i32_0;
                                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                                    l175 = l174;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l176 = s_i32_0;
                                                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                                                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                                                    l177 = l176;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l178 = s_i32_0;
                                                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                                    l179 = l178;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l180 = s_i32_0;
                                                    ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                                                    ops::i32_store(vm, 0, l180, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                                                    l181 = l180;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l182 = s_i32_0;
                                                    ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                                                    ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                                                    l183 = l182;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                                                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                                                    l185 = l184;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l186 = s_i32_0;
                                                    ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                                                    ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                                                    l187 = l186;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l188 = s_i32_0;
                                                    ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                                    ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                                    l189 = l188;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                                    l190 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l190, 0u32, l164)?;
                                                    ops::i32_store8(vm, 0, l190, 1u32, l165)?;
                                                    ops::i32_store8(vm, 0, l190, 2u32, l166)?;
                                                    ops::i32_store8(vm, 0, l190, 3u32, l167)?;
                                                    ops::i32_store8(vm, 0, l190, 4u32, l168)?;
                                                    ops::i32_store8(vm, 0, l190, 5u32, l169)?;
                                                    ops::i32_store(vm, 0, l190, 8u32, l173)?;
                                                    vm.deduct_1(host)?;
                                                    ops::i32_store(vm, 0, l190, 12u32, l175)?;
                                                    ops::i32_store(vm, 0, l190, 16u32, l177)?;
                                                    ops::i32_store(vm, 0, l190, 20u32, l179)?;
                                                    ops::i32_store(vm, 0, l190, 24u32, l181)?;
                                                    ops::i32_store(vm, 0, l190, 28u32, l183)?;
                                                    ops::i32_store(vm, 0, l190, 32u32, l185)?;
                                                    ops::i32_store(vm, 0, l190, 36u32, l187)?;
                                                    ops::i32_store(vm, 0, l190, 40u32, l189)?;
                                                    l191 = l190;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l192 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l192, 0u32, l163)?;
                                                    ops::i32_store(vm, 0, l192, 4u32, l191)?;
                                                    s_i32_0 = l192;
                                                }
                                            }
                                            l193 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l193, 0u32)?;
                                            'blk_35: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
                                                    l194 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l194, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l81, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            l195 = s_i32_0;
                                            'blk_36: {
                                                if l195 != 0 {
                                                    l196 = l147;
                                                    l197 = 1i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                                    'blk_37: {
                                                        if ops::i64_lt_u(l196, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l196, l197, host)?;
                                                            l198 = 1i32;
                                                            l199 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l200 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l200, 0u32, l198)?;
                                                            ops::i32_store8(vm, 0, l200, 1u32, l199)?;
                                                            s_i32_0 = l200;
                                                        } else {
                                                            l201 = 0i32;
                                                            l202 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                            l203 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l203, 0u32, l201)?;
                                                            ops::i32_store8(vm, 0, l203, 1u32, l202)?;
                                                            s_i32_0 = l203;
                                                        }
                                                    }
                                                    l204 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l204, 0u32)?;
                                                    'blk_38: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l204, 1u32)?;
                                                            l205 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l147, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l147 = ops::i64_add(l147, 1i64);
                                    continue 'blk_30;
                                    break 'blk_30;
                                }
                            }
                        } else {
                        }
                    }
                    'blk_39: {
                        if ops::i64_eq(l28, l8) != 0 {
                            s_i32_0 = ops::i32_eqz(l9);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_40: {
                        if s_i32_0 != 0 {
                            l206 = 0i64;
                            'blk_41: {
                                'blk_42: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l206, l8)) != 0 {
                                        break 'blk_41;
                                    }
                                    l207 = l206;
                                    s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    'blk_43: {
                                        if ops::i64_lt_u(l207, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l208 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l41, l207, host)?;
                                            l209 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l210 = s_i32_0;
                                            ops::i32_store8(vm, 0, l210, 0u32, l208)?;
                                            ops::i32_store8(vm, 0, l210, 1u32, l209)?;
                                            s_i32_0 = l210;
                                        } else {
                                            l211 = 0i32;
                                            l212 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                            l213 = s_i32_0;
                                            ops::i32_store8(vm, 0, l213, 0u32, l211)?;
                                            ops::i32_store8(vm, 0, l213, 1u32, l212)?;
                                            s_i32_0 = l213;
                                        }
                                    }
                                    l214 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
                                    'blk_44: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l214, 1u32)?;
                                            l215 = s_i32_0;
                                            s_i32_0 = l215;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l216 = s_i32_0;
                                    'blk_45: {
                                        if ops::i32_eqz(l216) != 0 {
                                            l217 = l206;
                                            l218 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l41, 4u32)?;
                                            'blk_46: {
                                                if ops::i64_lt_u(l217, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l41, l217, l218, host)?;
                                                    l219 = 1i32;
                                                    l220 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l221 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l221, 0u32, l219)?;
                                                    ops::i32_store8(vm, 0, l221, 1u32, l220)?;
                                                    s_i32_0 = l221;
                                                } else {
                                                    l222 = 0i32;
                                                    l223 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                                    l224 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l224, 0u32, l222)?;
                                                    ops::i32_store8(vm, 0, l224, 1u32, l223)?;
                                                    s_i32_0 = l224;
                                                }
                                            }
                                            l225 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l225, 0u32)?;
                                            'blk_47: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l225, 1u32)?;
                                                    l226 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l42, l206, host)?;
                                        } else {
                                        }
                                    }
                                    l206 = ops::i64_add(l206, 1i64);
                                    continue 'blk_42;
                                    break 'blk_42;
                                }
                            }
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l27, s_i32_1, host)?;
                }
            }
            l28 = ops::i64_add(l28, 1i64);
            continue 'blk_12;
            break 'blk_12;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l27, host)?;
    l227 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l227);
    }

    #[inline(never)]
    pub fn f_8be4e1075a4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            l6 = l0;
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    l12 = 0i32;
                    l13 = 0i32;
                    l14 = 0i32;
                    l15 = 0i32;
                    l16 = 0i32;
                    l17 = 0i32;
                    l18 = 0i64;
                    l19 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    l21 = l20;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                    l33 = l32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l12)?;
                    ops::i32_store8(vm, 0, l38, 1u32, l13)?;
                    ops::i32_store8(vm, 0, l38, 2u32, l14)?;
                    ops::i32_store8(vm, 0, l38, 3u32, l15)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l38, 5u32, l17)?;
                    ops::i32_store(vm, 0, l38, 8u32, l21)?;
                    ops::i32_store(vm, 0, l38, 12u32, l23)?;
                    ops::i32_store(vm, 0, l38, 16u32, l25)?;
                    ops::i32_store(vm, 0, l38, 20u32, l27)?;
                    ops::i32_store(vm, 0, l38, 24u32, l29)?;
                    ops::i32_store(vm, 0, l38, 28u32, l31)?;
                    ops::i32_store(vm, 0, l38, 32u32, l33)?;
                    ops::i32_store(vm, 0, l38, 36u32, l35)?;
                    ops::i32_store(vm, 0, l38, 40u32, l37)?;
                    l39 = l38;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l11)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    s_i32_0 = l40;
                }
            }
            vm.deduct_1(host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    l42 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l42, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l43 = s_i32_0;
            'blk_5: {
                if l43 != 0 {
                    l44 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l44);
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l45 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_4aefb03ad076(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    'blk_1: {
        if ops::i64_lt_u(l5, l2) != 0 {
            l7 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l7);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_eq(l5, l2) != 0 {
            l8 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    l10 = l5;
    s_i32_1 = ops::i32_load(vm, 0, l9, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l10, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            s_i32_0 = l13;
        } else {
            l14 = 0i32;
            l15 = 0i32;
            l16 = 0i32;
            l17 = 0i32;
            l18 = 0i32;
            l19 = 0i32;
            l20 = 0i32;
            l21 = 0i64;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l15)?;
            ops::i32_store8(vm, 0, l41, 1u32, l16)?;
            ops::i32_store8(vm, 0, l41, 2u32, l17)?;
            ops::i32_store8(vm, 0, l41, 3u32, l18)?;
            ops::i32_store8(vm, 0, l41, 4u32, l19)?;
            ops::i32_store8(vm, 0, l41, 5u32, l20)?;
            ops::i32_store(vm, 0, l41, 8u32, l24)?;
            ops::i32_store(vm, 0, l41, 12u32, l26)?;
            ops::i32_store(vm, 0, l41, 16u32, l28)?;
            ops::i32_store(vm, 0, l41, 20u32, l30)?;
            ops::i32_store(vm, 0, l41, 24u32, l32)?;
            ops::i32_store(vm, 0, l41, 28u32, l34)?;
            ops::i32_store(vm, 0, l41, 32u32, l36)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 36u32, l38)?;
            ops::i32_store(vm, 0, l41, 40u32, l40)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l43 = s_i32_0;
            ops::i32_store8(vm, 0, l43, 0u32, l14)?;
            ops::i32_store(vm, 0, l43, 4u32, l42)?;
            s_i32_0 = l43;
        }
    }
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 12u32)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            s_i32_0 = l46;
        }
    }
    l47 = s_i32_0;
    l48 = l0;
    l49 = l5;
    s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
    'blk_5: {
        if ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l50 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l48, l49, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store8(vm, 0, l52, 0u32, l50)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            s_i32_0 = l52;
        } else {
            l53 = 0i32;
            l54 = 0i32;
            l55 = 0i32;
            l56 = 0i32;
            l57 = 0i32;
            l58 = 0i32;
            l59 = 0i32;
            l60 = 0i64;
            l61 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l80 = s_i32_0;
            ops::i32_store8(vm, 0, l80, 0u32, l54)?;
            ops::i32_store8(vm, 0, l80, 1u32, l55)?;
            ops::i32_store8(vm, 0, l80, 2u32, l56)?;
            ops::i32_store8(vm, 0, l80, 3u32, l57)?;
            ops::i32_store8(vm, 0, l80, 4u32, l58)?;
            ops::i32_store8(vm, 0, l80, 5u32, l59)?;
            ops::i32_store(vm, 0, l80, 8u32, l63)?;
            ops::i32_store(vm, 0, l80, 12u32, l65)?;
            ops::i32_store(vm, 0, l80, 16u32, l67)?;
            ops::i32_store(vm, 0, l80, 20u32, l69)?;
            ops::i32_store(vm, 0, l80, 24u32, l71)?;
            ops::i32_store(vm, 0, l80, 28u32, l73)?;
            ops::i32_store(vm, 0, l80, 32u32, l75)?;
            ops::i32_store(vm, 0, l80, 36u32, l77)?;
            ops::i32_store(vm, 0, l80, 40u32, l79)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l53)?;
            ops::i32_store(vm, 0, l82, 4u32, l81)?;
            s_i32_0 = l82;
        }
    }
    l83 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
            l84 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l84, 28u32)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            s_i32_0 = l85;
        }
    }
    l86 = s_i32_0;
    l87 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
    l89 = s_i32_0;
    l90 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l90, l89) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l88, ops::i32_mul(l90, 4i32)), 0u32)?;
            l91 = s_i32_0;
            'blk_9: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l86, l91, host)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l92 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l6)?;
                        return Ok(l92);
                    } else {
                    }
                }
            }
            l90 = ops::i32_add(l90, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
    'blk_11: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l93 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l93);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l47, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l94 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l94);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 5usize, l0, l1, l2, l47, host)?;
    l95 = ops::i32_eqz(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_71a779177ee5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l3, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l4, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l4, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l5, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l5, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l6 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_74c4ec35a5be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 96i64, host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l3 = s_i32_1;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l3, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l3, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l3, 18u32, 100i32)?;
    l4 = l3;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 115i32)?;
    l6 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l4)?;
    ops::i32_store(vm, 0, l7, 20u32, l6)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_2;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, 0i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l9, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l9, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l9, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l9, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l9, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l10, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l10, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l10, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l10, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l11, 19u32, 112i32)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l11, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l12, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l12, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l13, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l13, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l13, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l13, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l13, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l13, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l13, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 21i32, host)?;
    l14 = s_i32_1;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l14, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l14, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l14, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l15, 17u32, 107i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l16, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l16, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
    l17 = s_i32_1;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l17, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l17, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l17, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l17, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l17, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l17, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
    l18 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l18, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l19 = s_i32_1;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l19, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l19, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l19, 18u32, 114i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
    l20 = s_i32_1;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l20, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l20, 17u32, 101i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l21 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_fa41448e046f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 100i32)?;
    l3 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 115i32)?;
    l5 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l14);
        } else {
        }
    }
    l15 = 0i32;
    l16 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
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
                s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                l22 = 1114112i64;
                l23 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l24 = s_i32_4;
                ops::i64_store(vm, 0, l24, 0u32, l22)?;
                ops::i64_store(vm, 0, l24, 8u32, l23)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l8, 1i32, s_i32_2, 0i32, l24, 1i32, s_i32_6, host)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l26 = l8;
                        l27 = 0i32;
                        l28 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l25, 12u32)?;
                        l29 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l30 = s_i32_0;
                        ops::i32_store(vm, 0, l30, 0u32, l26)?;
                        ops::i32_store8(vm, 0, l30, 4u32, l27)?;
                        ops::i32_store8(vm, 0, l30, 5u32, l28)?;
                        ops::i32_store(vm, 0, l30, 8u32, l29)?;
                        l31 = l30;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l31);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l33 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                l34 = s_i32_0;
                l35 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l35, l34) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                        l36 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l37 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l37, host)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, l37, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l39 = l8;
                                    l40 = 0i32;
                                    l41 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store(vm, 0, l43, 0u32, l39)?;
                                    ops::i32_store8(vm, 0, l43, 4u32, l40)?;
                                    ops::i32_store8(vm, 0, l43, 5u32, l41)?;
                                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                                    l44 = l43;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                            l45 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                            'blk_12: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l46 = 1114112i64;
                                    l47 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l48 = s_i32_2;
                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l45, 0i64, l48, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                    'blk_13: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l49 = 1114112i64;
                                            l50 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l51 = s_i32_2;
                                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l45, 2i64, l51, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l8, l37, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l53 = l8;
                                    l54 = 0i32;
                                    l55 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                                    l56 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l57 = s_i32_0;
                                    ops::i32_store(vm, 0, l57, 0u32, l53)?;
                                    ops::i32_store8(vm, 0, l57, 4u32, l54)?;
                                    ops::i32_store8(vm, 0, l57, 5u32, l55)?;
                                    ops::i32_store(vm, 0, l57, 8u32, l56)?;
                                    l58 = l57;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l58);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l59 = s_i32_1;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l59, 16u32, 7152953590211110244i64)?;
                            ops::i32_store8(vm, 0, l59, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l59, 25u32, 68i32)?;
                            ops::i32_store8(vm, 0, l59, 26u32, 99i32)?;
                            ops::i32_store8(vm, 0, l59, 27u32, 116i32)?;
                            ops::i32_store8(vm, 0, l59, 28u32, 102i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l59, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l15 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l60 = s_i32_1;
                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                    ops::i32_store(vm, 0, l60, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l60, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l60, 16u32, 7152953590211112549i64)?;
                                    ops::i32_store8(vm, 0, l60, 24u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l60, 25u32, 68i32)?;
                                    ops::i32_store8(vm, 0, l60, 26u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l60, 27u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l60, 28u32, 102i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l60, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l16 = 1i32;
                                        } else {
                                        }
                                    }
                                }
                            }
                            'blk_18: {
                                if l15 != 0 {
                                    s_i32_0 = l16;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    l61 = l8;
                                    l62 = 1i32;
                                    l63 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l64 = s_i32_0;
                                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                    l65 = l64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, l61)?;
                                    ops::i32_store8(vm, 0, l66, 4u32, l62)?;
                                    ops::i32_store8(vm, 0, l66, 5u32, l63)?;
                                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                    l67 = l66;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l67);
                                } else {
                                }
                            }
                        }
                        l35 = ops::i32_add(l35, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l68 = l8;
    l69 = 1i32;
    'blk_20: {
        if l15 != 0 {
            s_i32_0 = l16;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    l72 = l71;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, l68)?;
    ops::i32_store8(vm, 0, l73, 4u32, l69)?;
    ops::i32_store8(vm, 0, l73, 5u32, l70)?;
    ops::i32_store(vm, 0, l73, 8u32, l72)?;
    l74 = l73;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l74);
    }

    #[inline(never)]
    pub fn f_dc8a69634de6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            l18 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = l20;
        } else {
            l21 = 0i32;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_055a1de2956b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 2i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l7 = 1114112i64;
                    l8 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l9 = s_i32_2;
                    ops::i64_store(vm, 0, l9, 0u32, l7)?;
                    ops::i64_store(vm, 0, l9, 8u32, l8)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l9, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_5f9e7ecaad6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 1i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_596d5afe3da8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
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
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l13 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l18, host)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l18, host)?;
                        l12 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l18, host)?;
                    } else {
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l19 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            l20 = l19;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l13, l20, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                } else {
                    l24 = 0i32;
                    l25 = 0i64;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = l31;
                } else {
                    break 'blk_6;
                }
            }
            l32 = s_i32_0;
            l19 = ops::i64_add(l19, 1i64);
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_1, 1i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l34 = l3;
                    l35 = 0i32;
                    l36 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l35)?;
                    ops::i32_store8(vm, 0, l38, 5u32, l36)?;
                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    'blk_12: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l42 = 1114112i64;
                            l43 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_2;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l41, 0i64, l44, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l45 = l3;
                            l46 = 1i32;
                            l47 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l46)?;
                            ops::i32_store8(vm, 0, l50, 5u32, l47)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l53 = l3;
                            l54 = 1i32;
                            l55 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l53)?;
                            ops::i32_store8(vm, 0, l58, 4u32, l54)?;
                            ops::i32_store8(vm, 0, l58, 5u32, l55)?;
                            ops::i32_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l60 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                    l62 = s_i32_0;
                    l63 = 0i32;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l63, l62) != 0 {
                                break 'blk_15;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 4i32)), 0u32)?;
                            l64 = s_i32_0;
                            'blk_17: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l64, host)?;
                                'blk_18: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l64, host)?;
                                        l12 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l64, host)?;
                                    } else {
                                    }
                                }
                            }
                            l63 = ops::i32_add(l63, 1i32);
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                } else {
                }
            }
            vm.deduct_1(host)?;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l65 = l3;
    l66 = 1i32;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l65)?;
    ops::i32_store8(vm, 0, l70, 4u32, l66)?;
    ops::i32_store8(vm, 0, l70, 5u32, l67)?;
    ops::i32_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_6c6f1bce2029(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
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
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l3;
            l14 = 0i32;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l13)?;
            ops::i32_store8(vm, 0, l17, 4u32, l14)?;
            ops::i32_store8(vm, 0, l17, 5u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = l3;
            l20 = 1i32;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l4, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l27 = l3;
                    l28 = 0i32;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 5u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            l33 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                    'blk_8: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l35 = 1114112i64;
                            l36 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l37 = s_i32_2;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l34, 0i64, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l33 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            l38 = l3;
            l39 = 1i32;
            l40 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store8(vm, 0, l43, 5u32, l40)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l44);
        } else {
        }
    }
    l45 = l3;
    l46 = 1i32;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l45)?;
    ops::i32_store8(vm, 0, l50, 4u32, l46)?;
    ops::i32_store8(vm, 0, l50, 5u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_102ee4f69e71(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                if l5 != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, l2, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                if l5 != 0 {
                    s_i32_0 = 4i32;
                } else {
                    s_i32_0 = 3i32;
                }
            }
            l8 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_916a1e6ffa42(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l5;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store8(vm, 0, l10, 5u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l5;
            l13 = 1i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store8(vm, 0, l17, 5u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
    l19 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, l19, host)?;
    l20 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l20, l23, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l24 = l5;
            l25 = 1i32;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l24)?;
            ops::i32_store8(vm, 0, l29, 4u32, l25)?;
            ops::i32_store8(vm, 0, l29, 5u32, l26)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l30);
        } else {
        }
    }
    l31 = ops::i64_add(l20, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, l31, host)?;
    l32 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l2, l32, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l34 = l5;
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
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l40);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, s_i64_1, host)?;
    l41 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_6: {
        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l42 = 1114112i64;
            l43 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l44 = s_i32_2;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l41, l44, host)?;
            l45 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l45, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l45, s_i32_1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l46 = l5;
                    l47 = 1i32;
                    l48 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    l50 = l49;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l51, 4u32, l47)?;
                    ops::i32_store8(vm, 0, l51, 5u32, l48)?;
                    ops::i32_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l52);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, l2, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
    l5 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = l5;
            l55 = 0i32;
            l56 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l53, 8u32)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l54)?;
            ops::i32_store8(vm, 0, l58, 4u32, l55)?;
            ops::i32_store8(vm, 0, l58, 5u32, l56)?;
            ops::i32_store(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_5 = ops::i32_load8_u(vm, 0, l53, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 9usize, l2, 1i64, l19, l31, l32, s_i32_5, host)?;
    l60 = s_i32_0;
    l61 = l5;
    l62 = 1i32;
    l63 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
    l65 = l64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l66 = s_i32_0;
    ops::i32_store(vm, 0, l66, 0u32, l61)?;
    ops::i32_store8(vm, 0, l66, 4u32, l62)?;
    ops::i32_store8(vm, 0, l66, 5u32, l63)?;
    ops::i32_store(vm, 0, l66, 8u32, l65)?;
    l67 = l66;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l67);
    }

    #[inline(never)]
    pub fn f_7ecd42fd9c64_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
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
    let mut l64: i64 = 0i64;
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
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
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
    let mut l113: i32 = 0i32;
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
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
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
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, 1i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l4;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store8(vm, 0, l16, 5u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l19 = l4;
            l20 = 1i32;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    l26 = 1114112i64;
    l27 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_2;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, 0i64, l28, host)?;
    l29 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l30 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l30) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l31 = 8589934592i64;
            l32 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l33, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l35 = l4;
                    l36 = 0i32;
                    l37 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l35)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l36)?;
                    ops::i32_store8(vm, 0, l39, 5u32, l37)?;
                    ops::i32_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 5u32)?;
            l30 = s_i32_0;
        } else {
        }
    }
    'blk_7: {
        if l30 != 0 {
            l41 = l4;
            l42 = l1;
            l43 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l41;
            let __t1 = l42;
            let __t2 = l43;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 11usize, __t0, __t1, __t2);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l44 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
    l45 = s_i32_0;
    'blk_8: {
        if ops::i32_eqz(l44) != 0 {
            s_i32_0 = ops::i32_eqz(l45);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l46 = 8589934592i64;
            l47 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l48 = s_i32_1;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l48, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
                    l49 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l50 = l4;
                            l51 = 0i32;
                            l52 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 8u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, l50)?;
                            ops::i32_store8(vm, 0, l54, 4u32, l51)?;
                            ops::i32_store8(vm, 0, l54, 5u32, l52)?;
                            ops::i32_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 5u32)?;
                    l44 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l44) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, s_i32_2, host)?;
                            l56 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 4u32)?;
                            'blk_13: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l57 = l4;
                                    l58 = 0i32;
                                    l59 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l56, 8u32)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store(vm, 0, l61, 0u32, l57)?;
                                    ops::i32_store8(vm, 0, l61, 4u32, l58)?;
                                    ops::i32_store8(vm, 0, l61, 5u32, l59)?;
                                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                                    l62 = l61;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 5u32)?;
                            l45 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l63 = l18;
    'blk_14: {
        if l44 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l45;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, 1i64, host)?;
            l64 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l65 = 1114112i64;
                    l66 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l67 = s_i32_2;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l64, l67, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l18, ops::i64_add(l64, 1i64), host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l69 = l4;
                            l70 = 1i32;
                            l71 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                            l73 = l72;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l69)?;
                            ops::i32_store8(vm, 0, l74, 4u32, l70)?;
                            ops::i32_store8(vm, 0, l74, 5u32, l71)?;
                            ops::i32_store(vm, 0, l74, 8u32, l73)?;
                            l75 = l74;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l68, 8u32)?;
                    l64 = s_i64_0;
                } else {
                    l64 = ops::i64_add(l64, 1i64);
                }
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l64, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l64, host)?;
                    l64 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    'blk_21: {
                        if ops::i64_ge_u(l64, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l76 = 1114112i64;
                            l77 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l78 = s_i32_2;
                            ops::i64_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l64, l78, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_3 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 14usize, l18, l64, s_i32_2, s_i32_3, host)?;
                    l64 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l64, host)?;
            l64 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l79 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
            'blk_23: {
                if ops::i64_ge_u(l64, l79) != 0 {
                    l80 = l4;
                    l81 = 1i32;
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store(vm, 0, l85, 0u32, l80)?;
                    ops::i32_store8(vm, 0, l85, 4u32, l81)?;
                    ops::i32_store8(vm, 0, l85, 5u32, l82)?;
                    ops::i32_store(vm, 0, l85, 8u32, l84)?;
                    l86 = l85;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                } else {
                }
            }
            l87 = l18;
            l88 = l64;
            l89 = l79;
            'blk_24: {
                if ops::i64_le_u(l88, l89) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l87, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l89, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l90 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l87, l88, l89, host)?;
                    vm.deduct_1(host)?;
                    l91 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store8(vm, 0, l92, 0u32, l90)?;
                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                    s_i32_0 = l92;
                } else {
                    l93 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l94 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    l95 = l94;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l93)?;
                    ops::i32_store(vm, 0, l96, 4u32, l95)?;
                    s_i32_0 = l96;
                }
            }
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = l98;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    s_i32_0 = l99;
                }
            }
            l63 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l100 = ops::i64_extend_i32_u(s_i32_0);
    'blk_27: {
        if ops::i64_lt_u(l100, 6i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l101 = 1114112i64;
            l102 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l103 = s_i32_2;
            ops::i64_store(vm, 0, l103, 0u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 0i64, l103, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l104 = 1114112i64;
                    l105 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l106 = s_i32_2;
                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, ops::i64_sub(l100, 1i64), l106, host)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l107 = 1114112i64;
                            l108 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l109 = s_i32_2;
                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 1i64, l109, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l110 = l4;
            l111 = 1i32;
            l112 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, l110)?;
            ops::i32_store8(vm, 0, l115, 4u32, l111)?;
            ops::i32_store8(vm, 0, l115, 5u32, l112)?;
            ops::i32_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l116));
        } else {
        }
    }
    l117 = 1114112i64;
    l118 = 0i64;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l119 = s_i32_2;
    ops::i64_store(vm, 0, l119, 0u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, 2i64, l119, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    l120 = ops::i32_eqz(s_i32_0);
    l121 = 3i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l63, 2i64, host)?;
    l122 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l122, 0u32)?;
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
            l123 = s_i32_0;
            'blk_32: {
                if l120 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l123, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l124 = l4;
                    l125 = 1i32;
                    l126 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l127 = s_i32_0;
                    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                    l128 = l127;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, l124)?;
                    ops::i32_store8(vm, 0, l129, 4u32, l125)?;
                    ops::i32_store8(vm, 0, l129, 5u32, l126)?;
                    ops::i32_store(vm, 0, l129, 8u32, l128)?;
                    l130 = l129;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l130));
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l123, 8u32)?;
            l121 = s_i64_0;
        } else {
            l131 = l4;
            l132 = 1i32;
            l133 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, l131)?;
            ops::i32_store8(vm, 0, l136, 4u32, l132)?;
            ops::i32_store8(vm, 0, l136, 5u32, l133)?;
            ops::i32_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l63, l121, host)?;
    l138 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l63, l138, host)?;
    l139 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l139, 0u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l140 = l4;
            l141 = 1i32;
            l142 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l143 = s_i32_0;
            ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
            ops::i32_store(vm, 0, l143, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
            l144 = l143;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, l140)?;
            ops::i32_store8(vm, 0, l145, 4u32, l141)?;
            ops::i32_store8(vm, 0, l145, 5u32, l142)?;
            ops::i32_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l146));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l139, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l63, s_i64_1, host)?;
    l147 = s_i64_0;
    'blk_35: {
        if ops::i64_ge_u(l147, l100) != 0 {
            s_i32_0 = 1i32;
        } else {
            l148 = 1114112i64;
            l149 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l150 = s_i32_2;
            ops::i64_store(vm, 0, l150, 0u32, l148)?;
            ops::i64_store(vm, 0, l150, 8u32, l149)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, l147, l150, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_36: {
        if s_i32_0 != 0 {
            l151 = l4;
            l152 = 1i32;
            l153 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l154 = s_i32_0;
            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
            ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
            l155 = l154;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l156 = s_i32_0;
            ops::i32_store(vm, 0, l156, 0u32, l151)?;
            ops::i32_store8(vm, 0, l156, 4u32, l152)?;
            ops::i32_store8(vm, 0, l156, 5u32, l153)?;
            ops::i32_store(vm, 0, l156, 8u32, l155)?;
            l157 = l156;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l157));
        } else {
        }
    }
    l158 = ops::i64_add(l147, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l63, l158, host)?;
    l159 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l63, l159, host)?;
    l160 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l160, 0u32)?;
    'blk_37: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l161 = l4;
            l162 = 1i32;
            l163 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, l161)?;
            ops::i32_store8(vm, 0, l166, 4u32, l162)?;
            ops::i32_store8(vm, 0, l166, 5u32, l163)?;
            ops::i32_store(vm, 0, l166, 8u32, l165)?;
            l167 = l166;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l160, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l63, s_i64_1, host)?;
    l168 = s_i64_0;
    'blk_38: {
        if ops::i64_lt_u(l168, l100) != 0 {
            l169 = 1114112i64;
            l170 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l171 = s_i32_2;
            ops::i64_store(vm, 0, l171, 0u32, l169)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l171, 8u32, l170)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l63, l168, l171, host)?;
            l172 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l172, s_i32_1, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l172, s_i32_1, host)?;
                }
            }
            'blk_40: {
                if s_i32_0 != 0 {
                    l173 = l4;
                    l174 = 1i32;
                    l175 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l176 = s_i32_0;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, l173)?;
                    ops::i32_store8(vm, 0, l178, 4u32, l174)?;
                    ops::i32_store8(vm, 0, l178, 5u32, l175)?;
                    ops::i32_store(vm, 0, l178, 8u32, l177)?;
                    l179 = l178;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l179));
                } else {
                }
            }
        } else {
        }
    }
    l180 = l44;
    'blk_41: {
        if ops::i32_eqz(l180) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l4, l63, host)?;
            l181 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l181, 0u32)?;
            l4 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 4u32)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l182 = l4;
                    l183 = 0i32;
                    l184 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l181, 8u32)?;
                    l185 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l186 = s_i32_0;
                    ops::i32_store(vm, 0, l186, 0u32, l182)?;
                    ops::i32_store8(vm, 0, l186, 4u32, l183)?;
                    ops::i32_store8(vm, 0, l186, 5u32, l184)?;
                    ops::i32_store(vm, 0, l186, 8u32, l185)?;
                    l187 = l186;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l187));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l181, 5u32)?;
            l180 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 21usize, l63, l121, l138, l158, l159, l180, host)?;
    l188 = s_i32_0;
    vm.deduct_1(host)?;
    l189 = l4;
    l190 = 1i32;
    l191 = l188;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l192 = s_i32_0;
    ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
    ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
    l193 = l192;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l194 = s_i32_0;
    ops::i32_store(vm, 0, l194, 0u32, l189)?;
    ops::i32_store8(vm, 0, l194, 4u32, l190)?;
    ops::i32_store8(vm, 0, l194, 5u32, l191)?;
    ops::i32_store(vm, 0, l194, 8u32, l193)?;
    l195 = l194;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l195));
    }

    #[inline(never)]
    pub fn f_7ecd42fd9c64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7ecd42fd9c64_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ff5c78dfbcb4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store8(vm, 0, l5, 1u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l17 = 1i32;
                        l18 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                        ops::i32_store8(vm, 0, l19, 1u32, l18)?;
                        l20 = l19;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l20);
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l21 = 1i32;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
    ops::i32_store8(vm, 0, l23, 1u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_42d02082c55d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 7152877814154554981i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7018141438800053844i64)?;
            ops::i32_store8(vm, 0, l7, 40u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l11 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l11, s_i32_1, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l13)?;
            ops::i32_store(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l19)?;
    ops::i32_store(vm, 0, l23, 4u32, l20)?;
    ops::i32_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_cc20ba712f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 7152877814154554981i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7018141438800053844i64)?;
            ops::i32_store8(vm, 0, l6, 40u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l10 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l10, s_i32_1, 0i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l19)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l24);
        } else {
        }
    }
    l25 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    l28 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l25)?;
    ops::i32_store(vm, 0, l29, 4u32, l26)?;
    ops::i32_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_5e1fdf1672b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 8247343400078304068i64)?;
            ops::i32_store8(vm, 0, l5, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l5, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l5, 34u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store8(vm, 0, l7, 1u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l9 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store8(vm, 0, l14, 1u32, l12)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 5u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l20 = s_i32_0;
    ops::i32_store8(vm, 0, l20, 0u32, l16)?;
    ops::i32_store8(vm, 0, l20, 1u32, l17)?;
    ops::i32_store(vm, 0, l20, 4u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_ea8c01f38f2c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l5, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l5, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l5, 34u32, 84i32)?;
            ops::i32_store8(vm, 0, l5, 35u32, 70i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store8(vm, 0, l7, 1u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 1u32, l16)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l19);
        } else {
        }
    }
    l20 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 5u32)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l24 = s_i32_0;
    ops::i32_store8(vm, 0, l24, 0u32, l20)?;
    ops::i32_store8(vm, 0, l24, 1u32, l21)?;
    ops::i32_store(vm, 0, l24, 4u32, l23)?;
    l25 = l24;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_1dfd2d447d8d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l7, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l7, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l7, 34u32, 84i32)?;
            ops::i32_store8(vm, 0, l7, 35u32, 70i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l14, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l18)?;
            ops::i32_store(vm, 0, l22, 4u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 5u32)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, 0i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 8316213806932522101i64)?;
            ops::i64_store(vm, 0, l28, 32u32, 7453010377923194144i64)?;
            ops::i64_store(vm, 0, l28, 40u32, 2338616625293586208i64)?;
            ops::i32_store8(vm, 0, l28, 48u32, 97i32)?;
            ops::i32_store8(vm, 0, l28, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l28, 50u32, 112i32)?;
            ops::i32_store8(vm, 0, l28, 51u32, 117i32)?;
            ops::i32_store8(vm, 0, l28, 52u32, 98i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 39i32, host)?;
            l29 = s_i32_1;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 23i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l29, 8u32, 23i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l29, 16u32, 7021161508090636652i64)?;
            ops::i64_store(vm, 0, l29, 24u32, 2338042707150987634i64)?;
            ops::i32_store8(vm, 0, l29, 32u32, 114i32)?;
            ops::i32_store8(vm, 0, l29, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l29, 34u32, 117i32)?;
            ops::i32_store8(vm, 0, l29, 35u32, 116i32)?;
            ops::i32_store8(vm, 0, l29, 36u32, 105i32)?;
            ops::i32_store8(vm, 0, l29, 37u32, 110i32)?;
            ops::i32_store8(vm, 0, l29, 38u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l25)?;
            ops::i32_store(vm, 0, l31, 4u32, l27)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, 0i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l36, 24u32, 8316213806932522101i64)?;
                    ops::i64_store(vm, 0, l36, 32u32, 8079564523522977312i64)?;
                    ops::i64_store(vm, 0, l36, 40u32, 7449363159022137973i64)?;
                    ops::i32_store8(vm, 0, l36, 48u32, 101i32)?;
                    ops::i32_store8(vm, 0, l36, 49u32, 76i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 25i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 25i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l37, 16u32, 4068209979975283488i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 4068209979843030304i64)?;
                    ops::i64_store(vm, 0, l37, 32u32, 7956018264456437801i64)?;
                    ops::i32_store8(vm, 0, l37, 40u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l36, l37, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                    ops::i32_store(vm, 0, l39, 4u32, l35)?;
                    ops::i32_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l40);
                } else {
                }
            }
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l41)?;
            ops::i32_store(vm, 0, l45, 4u32, l42)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l46);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, 1i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 2i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 50i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 34i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 34i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l50, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l50, 24u32, 8026576055897257077i64)?;
                    ops::i64_store(vm, 0, l50, 32u32, 6998721842871563109i64)?;
                    ops::i64_store(vm, 0, l50, 40u32, 7793514839638631267i64)?;
                    ops::i32_store8(vm, 0, l50, 48u32, 47i32)?;
                    ops::i32_store8(vm, 0, l50, 49u32, 117i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 42i32, host)?;
                    l51 = s_i32_1;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 26i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 26i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l51, 16u32, 8444086712080867384i64)?;
                    ops::i64_store(vm, 0, l51, 24u32, 8315180351695628600i64)?;
                    ops::i64_store(vm, 0, l51, 32u32, 8463496726545265440i64)?;
                    ops::i32_store8(vm, 0, l51, 40u32, 114i32)?;
                    ops::i32_store8(vm, 0, l51, 41u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l50, l51, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store8(vm, 0, l53, 0u32, l47)?;
                    ops::i32_store(vm, 0, l53, 4u32, l49)?;
                    ops::i32_store(vm, 0, l53, 8u32, l52)?;
                    l54 = l53;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l54);
                } else {
                }
            }
            l55 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l55)?;
            ops::i32_store(vm, 0, l59, 4u32, l56)?;
            ops::i32_store(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 3i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 4i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            l63 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l64, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l64, 24u32, 8026576055897257077i64)?;
            ops::i64_store(vm, 0, l64, 32u32, 7214894624985346917i64)?;
            ops::i64_store(vm, 0, l64, 40u32, 6998705362868921189i64)?;
            ops::i32_store8(vm, 0, l64, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l64, 49u32, 40i32)?;
            ops::i32_store8(vm, 0, l64, 50u32, 100i32)?;
            ops::i32_store8(vm, 0, l64, 51u32, 99i32)?;
            ops::i32_store8(vm, 0, l64, 52u32, 115i32)?;
            ops::i32_store8(vm, 0, l64, 53u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l65 = s_i32_1;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l65, 16u32, 2317510353977622061i64)?;
            ops::i64_store(vm, 0, l65, 24u32, 2334393381065944946i64)?;
            ops::i64_store(vm, 0, l65, 32u32, 8247626254411852147i64)?;
            ops::i32_store8(vm, 0, l65, 40u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l64, l65, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l61)?;
            ops::i32_store(vm, 0, l67, 4u32, l63)?;
            ops::i32_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l68);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l17, host)?;
    l69 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 4u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = ops::i32_load(vm, 0, l69, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l70)?;
            ops::i32_store(vm, 0, l74, 4u32, l72)?;
            ops::i32_store(vm, 0, l74, 8u32, l73)?;
            l75 = l74;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l75);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l69, 5u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l76 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l77 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l79, 16u32, 7161128523421016398i64)?;
            ops::i64_store(vm, 0, l79, 24u32, 7161901415922868325i64)?;
            ops::i64_store(vm, 0, l79, 32u32, 7935469422924537971i64)?;
            ops::i64_store(vm, 0, l79, 40u32, 8245933105133679727i64)?;
            ops::i32_store8(vm, 0, l79, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l79, 49u32, 32i32)?;
            ops::i32_store8(vm, 0, l79, 50u32, 100i32)?;
            ops::i32_store8(vm, 0, l79, 51u32, 101i32)?;
            ops::i32_store8(vm, 0, l79, 52u32, 99i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l80 = s_i32_1;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l80, 16u32, 7152968978357642351i64)?;
            ops::i64_store(vm, 0, l80, 24u32, 7286934622324156020i64)?;
            ops::i64_store(vm, 0, l80, 32u32, 8314564539323474798i64)?;
            ops::i32_store8(vm, 0, l80, 40u32, 68i32)?;
            ops::i32_store8(vm, 0, l80, 41u32, 99i32)?;
            ops::i32_store8(vm, 0, l80, 42u32, 116i32)?;
            ops::i32_store8(vm, 0, l80, 43u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l79, l80, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l81 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l82 = s_i32_0;
            ops::i32_store8(vm, 0, l82, 0u32, l76)?;
            ops::i32_store(vm, 0, l82, 4u32, l78)?;
            ops::i32_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l83);
        } else {
        }
    }
    l84 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    vm.deduct_1(host)?;
    l85 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    l87 = l86;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l88 = s_i32_0;
    ops::i32_store8(vm, 0, l88, 0u32, l84)?;
    ops::i32_store(vm, 0, l88, 4u32, l85)?;
    ops::i32_store(vm, 0, l88, 8u32, l87)?;
    l89 = l88;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l89);
    }

    #[inline(never)]
    pub fn f_8bea8b51cb8f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l26: i32 = 0i32;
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
    let mut l55: i64 = 0i64;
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
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, 0i64, host)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_ge_u(l4, l3) != 0 {
            l5 = l0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l4, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l1;
            l15 = l4;
            l16 = l3;
            'blk_3: {
                if ops::i64_le_u(l15, l16) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l16, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l14, l15, l16, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                } else {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                }
            }
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l25 = s_i32_0;
                    s_i32_0 = l25;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    s_i32_0 = l26;
                }
            }
            l27 = s_i32_0;
            l28 = l0;
            l29 = 1i32;
            l30 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l28)?;
            ops::i32_store8(vm, 0, l31, 4u32, l29)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l4, 1i64), host)?;
    l33 = s_i64_0;
    'blk_6: {
        if ops::i64_ge_u(l33, l3) != 0 {
            s_i32_0 = 1i32;
        } else {
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l33, l36, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l37 = l0;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 56i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l39, 24u32, 2319692690148770848i64)?;
            ops::i64_store(vm, 0, l39, 32u32, 7152877783871678049i64)?;
            ops::i64_store(vm, 0, l39, 40u32, 7955925642476335392i64)?;
            ops::i64_store(vm, 0, l39, 48u32, 8243113871577276960i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, l37)?;
            ops::i32_store8(vm, 0, l41, 4u32, l38)?;
            ops::i32_store(vm, 0, l41, 8u32, l40)?;
            l42 = l41;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l42);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l33, 1i64), host)?;
    l43 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l1, l43, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l45 = l0;
            l46 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 51i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 35i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 35i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l47, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l47, 24u32, 6998668901801159024i64)?;
            ops::i64_store(vm, 0, l47, 32u32, 2333783938056942694i64)?;
            ops::i64_store(vm, 0, l47, 40u32, 2333783937080572209i64)?;
            ops::i32_store8(vm, 0, l47, 48u32, 54i32)?;
            ops::i32_store8(vm, 0, l47, 49u32, 52i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l47, 50u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l47, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l45)?;
            ops::i32_store8(vm, 0, l49, 4u32, l46)?;
            ops::i32_store(vm, 0, l49, 8u32, l48)?;
            s_i32_0 = l49;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
            l50 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l50, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l0, s_i32_1, host)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l52 = l51;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l52);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
            l53 = s_i64_0;
            l54 = l1;
            l55 = l53;
            l56 = l3;
            'blk_10: {
                if ops::i64_le_u(l55, l56) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l54, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l56, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l57 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l54, l55, l56, host)?;
                    l58 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                    s_i32_0 = l59;
                } else {
                    vm.deduct_1(host)?;
                    l60 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                    ops::i32_store(vm, 0, l63, 4u32, l62)?;
                    s_i32_0 = l63;
                }
            }
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 0u32)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                    l65 = s_i32_0;
                    s_i32_0 = l65;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    s_i32_0 = l66;
                }
            }
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l68 = s_i32_0;
            l69 = 1i32;
            l70 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l68)?;
            ops::i32_store8(vm, 0, l71, 4u32, l69)?;
            ops::i32_store(vm, 0, l71, 8u32, l70)?;
            s_i32_0 = l71;
        }
    }
    l72 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_595cc7126a91_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 53i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 37i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 37i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 5504919787791392868i64)?;
            ops::i64_store(vm, 0, l5, 32u32, 2329035451995018031i64)?;
            ops::i64_store(vm, 0, l5, 40u32, 8295742030116843373i64)?;
            ops::i32_store8(vm, 0, l5, 48u32, 116i32)?;
            ops::i32_store8(vm, 0, l5, 49u32, 114i32)?;
            ops::i32_store8(vm, 0, l5, 50u32, 101i32)?;
            ops::i32_store8(vm, 0, l5, 51u32, 97i32)?;
            ops::i32_store8(vm, 0, l5, 52u32, 109i32)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
        }
    }
    l7 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l8 = s_i32_0;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l7 = 1i32;
                    } else {
                    }
                }
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if ops::i32_eqz(l7) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l1, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
                    l14 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 5u32)?;
            l7 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l3, l1, l7, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
    }

    #[inline(never)]
    pub fn f_595cc7126a91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_595cc7126a91_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b26d9c9b897d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l6 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, 0i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8030516718489137735i64)?;
            ops::i64_store(vm, 0, l8, 24u32, 8316213806932522101i64)?;
            ops::i64_store(vm, 0, l8, 32u32, 7453010377923194144i64)?;
            ops::i64_store(vm, 0, l8, 40u32, 2338616625293586208i64)?;
            ops::i64_store(vm, 0, l8, 48u32, 7163375852442361953i64)?;
            ops::i32_store8(vm, 0, l8, 56u32, 32i32)?;
            ops::i32_store8(vm, 0, l8, 57u32, 49i32)?;
            ops::i32_store8(vm, 0, l8, 58u32, 45i32)?;
            ops::i32_store8(vm, 0, l8, 59u32, 112i32)?;
            ops::i32_store8(vm, 0, l8, 60u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 61u32, 114i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 8223698699648593249i64)?;
            ops::i32_store8(vm, 0, l9, 24u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l9, 26u32, 116i32)?;
            ops::i32_store8(vm, 0, l9, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l9, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 29u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t0 = l10;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 1i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 2i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 57i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l11, 16u32, 8030516718489137735i64)?;
                    ops::i64_store(vm, 0, l11, 24u32, 8026576055897257077i64)?;
                    ops::i64_store(vm, 0, l11, 32u32, 7214894624985346917i64)?;
                    ops::i64_store(vm, 0, l11, 40u32, 2891422502707028837i64)?;
                    ops::i64_store(vm, 0, l11, 48u32, 2323344074179161964i64)?;
                    ops::i32_store8(vm, 0, l11, 56u32, 108i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
                    l12 = s_i32_1;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l12, 16u32, 7451613640428909871i64)?;
                    ops::i32_store8(vm, 0, l12, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l12, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l12, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l12, 27u32, 117i32)?;
                    ops::i32_store8(vm, 0, l12, 28u32, 114i32)?;
                    ops::i32_store8(vm, 0, l12, 29u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
                    l13 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    let __t1 = l13;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 3i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 4i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 58i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 42i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 42i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l14, 16u32, 8030516718489137735i64)?;
                            ops::i64_store(vm, 0, l14, 24u32, 8026576055897257077i64)?;
                            ops::i64_store(vm, 0, l14, 32u32, 7214894624985346917i64)?;
                            ops::i64_store(vm, 0, l14, 40u32, 2891422502707028837i64)?;
                            ops::i64_store(vm, 0, l14, 48u32, 7214834966586418020i64)?;
                            ops::i32_store8(vm, 0, l14, 56u32, 99i32)?;
                            ops::i32_store8(vm, 0, l14, 57u32, 115i32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
                            l15 = s_i32_1;
                            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                            ops::i32_store(vm, 0, l15, 4u32, 11i32)?;
                            ops::i32_store(vm, 0, l15, 8u32, 11i32)?;
                            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l15, 16u32, 8386105371570413609i64)?;
                            ops::i32_store8(vm, 0, l15, 24u32, 117i32)?;
                            ops::i32_store8(vm, 0, l15, 25u32, 114i32)?;
                            ops::i32_store8(vm, 0, l15, 26u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l15, host)?;
                            l16 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            let __t2 = l16;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t2);
                        } else {
                        }
                    }
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, 1i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, 0i32, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
            l18 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, 2i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, 1i32, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l20 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l5, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    vm.deduct_1(host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l22 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 61i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 45i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 45i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 7161128523421016398i64)?;
            ops::i64_store(vm, 0, l23, 24u32, 7161901415922868325i64)?;
            ops::i64_store(vm, 0, l23, 32u32, 7935469422924537971i64)?;
            ops::i64_store(vm, 0, l23, 40u32, 8245933105133679727i64)?;
            ops::i64_store(vm, 0, l23, 48u32, 7306086968195293300i64)?;
            ops::i32_store8(vm, 0, l23, 56u32, 68i32)?;
            ops::i32_store8(vm, 0, l23, 57u32, 99i32)?;
            ops::i32_store8(vm, 0, l23, 58u32, 115i32)?;
            ops::i32_store8(vm, 0, l23, 59u32, 68i32)?;
            ops::i32_store8(vm, 0, l23, 60u32, 99i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l24 = s_i32_1;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 7286934622324156020i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 8314564539323474798i64)?;
            ops::i32_store8(vm, 0, l24, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l24, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l24, 34u32, 116i32)?;
            ops::i32_store8(vm, 0, l24, 35u32, 102i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l23, l24, host)?;
            l25 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            let __t3 = l25;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l5, s_i32_1, 1i32, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
    l27 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
    }

    #[inline(never)]
    pub fn f_b26d9c9b897d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b26d9c9b897d_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4fb247896a6d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 28i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 28i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 8382079037483281733i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 7070707628785362785i64)?;
            ops::i64_store(vm, 0, l5, 32u32, 7575180353172958837i64)?;
            ops::i32_store8(vm, 0, l5, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l5, 41u32, 112i32)?;
            ops::i32_store8(vm, 0, l5, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l5, 43u32, 116i32)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l4, 0i32, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l8 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l8));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
    }

    #[inline(never)]
    pub fn f_4fb247896a6d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4fb247896a6d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d3e512c8792b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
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
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 42i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 8029109416688119109i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 7959375807727301988i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 8101528367765220452i64)?;
            ops::i32_store8(vm, 0, l6, 40u32, 117i32)?;
            ops::i32_store8(vm, 0, l6, 41u32, 116i32)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l5, 0i64, l10, host)?;
    l11 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
            l12 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l5, 1i64, host)?;
            l13 = s_i64_0;
            l14 = l5;
            l15 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l16 = ops::i64_extend_i32_u(s_i32_0);
            'blk_5: {
                if ops::i64_le_u(l15, l16) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l14, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l16, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l17 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l14, l15, l16, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    s_i32_0 = l19;
                } else {
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    l22 = l21;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                }
            }
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l25 = s_i32_0;
                    s_i32_0 = l25;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    s_i32_0 = l26;
                }
            }
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l27, l12, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
            l29 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    l30 = l4;
    l31 = l5;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t1 = l30;
    let __t2 = l31;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 11usize, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_d3e512c8792b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d3e512c8792b_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_98dcca149274_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    'blk_2: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 43i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 27i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 27i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 8030516791571672389i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 8458358670171403381i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7955925892426654830i64)?;
            ops::i32_store8(vm, 0, l6, 40u32, 112i32)?;
            ops::i32_store8(vm, 0, l6, 41u32, 117i32)?;
            ops::i32_store8(vm, 0, l6, 42u32, 116i32)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l5, 0i64, l10, host)?;
    l11 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l12 = l4;
            l13 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t1 = l12;
            let __t2 = l13;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 8usize, __t1, __t2);
        } else {
        }
    }
    l14 = 0i32;
    l15 = 0i64;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
            l15 = s_i64_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l11, s_i32_1, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l14 = 2i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l5, 1i64, host)?;
                    l15 = s_i64_0;
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l5, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 50i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l17, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l17, 24u32, 2334393381065944946i64)?;
            ops::i64_store(vm, 0, l17, 32u32, 8458358708737434436i64)?;
            ops::i64_store(vm, 0, l17, 40u32, 8102855830269617262i64)?;
            ops::i32_store8(vm, 0, l17, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l17, 49u32, 99i32)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t3 = l18;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l19 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l5, s_i64_1, host)?;
            l20 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
            'blk_8: {
                if ops::i64_ne(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 47i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 31i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 31i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7453010347690127956i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 2338334013408637984i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 7598827592797417065i64)?;
                    ops::i32_store8(vm, 0, l21, 40u32, 110i32)?;
                    ops::i32_store8(vm, 0, l21, 41u32, 101i32)?;
                    ops::i32_store8(vm, 0, l21, 42u32, 32i32)?;
                    ops::i32_store8(vm, 0, l21, 43u32, 115i32)?;
                    ops::i32_store8(vm, 0, l21, 44u32, 112i32)?;
                    ops::i32_store8(vm, 0, l21, 45u32, 101i32)?;
                    ops::i32_store8(vm, 0, l21, 46u32, 99i32)?;
                    l22 = l21;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t4 = l22;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t4);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            l23 = s_i32_0;
            l24 = l4;
            l25 = l23;
            l26 = l14;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t5 = l24;
            let __t6 = l25;
            let __t7 = l26;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 12usize, __t5, __t6, __t7);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_98dcca149274(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_98dcca149274_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0718394f7069_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
    }

    #[inline(never)]
    pub fn f_0718394f7069(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0718394f7069_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_494cd64e3194(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l3 = l6;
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
                s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                'blk_4: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
                        l12 = s_i32_0;
                        ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                        ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                        l13 = l12;
                        vm.set_mapped_i32(g_map, 0usize, l0)?;
                        return Ok(l13);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)), host)?;
                l14 = s_i32_0;
                l15 = l3;
                s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                l17 = s_i32_0;
                l18 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l18, l17) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                        l19 = s_i32_0;
                        'blk_7: {
                            l20 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                            l22 = s_i32_0;
                            l23 = 0i32;
                            'blk_8: {
                                'blk_9: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l23, l22) != 0 {
                                        break 'blk_8;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                                    l24 = s_i32_0;
                                    'blk_10: {
                                        l25 = l24;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
                                        l26 = s_i32_2;
                                        ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                        ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 16u32, l25)?;
                                        s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l26, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, s_i32_1, host)?;
                                    }
                                    l23 = ops::i32_add(l23, 1i32);
                                    continue 'blk_9;
                                    break 'blk_9;
                                }
                            }
                        }
                        l18 = ops::i32_add(l18, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
                l3 = s_i32_0;
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l27 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l27);
    }

}
