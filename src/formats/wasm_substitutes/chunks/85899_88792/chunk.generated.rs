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

//! Generated native Rust WebAssembly substitute chunk `85899_88792`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_62d1a1f21a40(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2524i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = l0;
            l4 = 2529i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l5 = l0;
                    l6 = 2532i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = l0;
                    l8 = 2543i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l9 = l0;
                            l10 = 2559i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l11 = l0;
                                    l12 = 2566i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            l13 = l0;
                                            l14 = 2569i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l15 = l0;
                                            l16 = 2572i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l16, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l17 = l0;
                                                    l18 = 2585i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l17, l18, host)?;
                                                    'blk_9: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l19 = l0;
                                                            l20 = 2610i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l20, host)?;
                                                            'blk_10: {
                                                                if s_i32_0 != 0 {
                                                                    l21 = l0;
                                                                    l22 = 2613i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_11: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l23 = l0;
                                                                    l24 = 2616i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l23, l24, host)?;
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
    l25 = s_i32_0;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_e17485966f96_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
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
        let mut l73: i32 = 0i32;
        let mut l74: i32 = 0i32;
        let mut l75: i32 = 0i32;
        let mut l76: i32 = 0i32;
        let mut l77: i32 = 0i32;
        let mut l78: i32 = 0i32;
        let mut l79: i64 = 0i64;
        let mut l80: i32 = 0i32;
        let mut l81: i32 = 0i32;
        let mut l82: i32 = 0i32;
        let mut l83: i32 = 0i32;
        let mut l84: i64 = 0i64;
        let mut l85: i32 = 0i32;
        let mut l86: i64 = 0i64;
        let mut l87: i32 = 0i32;
        let mut l88: i32 = 0i32;
        let mut l89: i32 = 0i32;
        let mut l90: i32 = 0i32;
        let mut l91: i32 = 0i32;
        let mut l92: i32 = 0i32;
        let mut l93: i32 = 0i32;
        let mut l94: i64 = 0i64;
        let mut l95: i32 = 0i32;
        let mut l96: i32 = 0i32;
        let mut l97: i32 = 0i32;
        let mut l98: i32 = 0i32;
        let mut l99: i32 = 0i32;
        let mut l100: i32 = 0i32;
        let mut l101: i32 = 0i32;
        let mut l102: i32 = 0i32;
        let mut l103: i64 = 0i64;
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
        let mut l144: i32 = 0i32;
        let mut l145: i32 = 0i32;
        let mut l146: i32 = 0i32;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i32 = 0i32;
        let mut l150: i64 = 0i64;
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
        let mut l193: i64 = 0i64;
        let mut l194: i32 = 0i32;
        let mut l195: i32 = 0i32;
        let mut l196: i64 = 0i64;
        let mut l197: i64 = 0i64;
        let mut l198: i32 = 0i32;
        let mut l199: i32 = 0i32;
        let mut l200: i32 = 0i32;
        let mut l201: i32 = 0i32;
        let mut l202: i32 = 0i32;
        let mut l203: i32 = 0i32;
        let mut l204: i32 = 0i32;
        let mut l205: i32 = 0i32;
        let mut l206: i64 = 0i64;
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
        let mut l239: i32 = 0i32;
        let mut l240: i32 = 0i32;
        let mut l241: i32 = 0i32;
        let mut l242: i32 = 0i32;
        let mut l243: i32 = 0i32;
        let mut l244: i32 = 0i32;
        let mut l245: i64 = 0i64;
        let mut l246: i32 = 0i32;
        let mut l247: i32 = 0i32;
        let mut l248: i32 = 0i32;
        let mut l249: i32 = 0i32;
        let mut l250: i32 = 0i32;
        let mut l251: i32 = 0i32;
        let mut l252: i64 = 0i64;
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
        let mut l279: i64 = 0i64;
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
        let mut l316: i64 = 0i64;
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
        let mut l342: i64 = 0i64;
        let mut l343: i32 = 0i32;
        let mut l344: i32 = 0i32;
        let mut l345: i32 = 0i32;
        let mut l346: i32 = 0i32;
        let mut l347: i32 = 0i32;
        let mut l348: i32 = 0i32;
        let mut l349: i64 = 0i64;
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
        let mut l370: i32 = 0i32;
        let mut l371: i32 = 0i32;
        let mut l372: i32 = 0i32;
        let mut l373: i32 = 0i32;
        let mut l374: i32 = 0i32;
        let mut l375: i32 = 0i32;
        let mut l376: i32 = 0i32;
        let mut l377: i32 = 0i32;
        let mut l378: i32 = 0i32;
        let mut l379: i32 = 0i32;
        let mut l380: i32 = 0i32;
        let mut l381: i32 = 0i32;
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
        let mut l398: i32 = 0i32;
        let mut l399: i32 = 0i32;
        let mut l400: i32 = 0i32;
        let mut l401: i32 = 0i32;
        let mut l402: i32 = 0i32;
        let mut l403: i32 = 0i32;
        let mut l404: i32 = 0i32;
        let mut l405: i32 = 0i32;
        let mut l406: i32 = 0i32;
        let mut l407: i32 = 0i32;
        let mut l408: i32 = 0i32;
        let mut l409: i32 = 0i32;
        let mut l410: i64 = 0i64;
        let mut l411: i32 = 0i32;
        let mut l412: i32 = 0i32;
        let mut l413: i32 = 0i32;
        let mut l414: i32 = 0i32;
        let mut l415: i32 = 0i32;
        let mut l416: i32 = 0i32;
        let mut l417: i64 = 0i64;
        let mut l418: i32 = 0i32;
        let mut l419: i32 = 0i32;
        let mut l420: i32 = 0i32;
        let mut l421: i32 = 0i32;
        let mut l422: i32 = 0i32;
        let mut l423: i32 = 0i32;
        let mut l424: i32 = 0i32;
        let mut l425: i32 = 0i32;
        let mut l426: i64 = 0i64;
        let mut l427: i32 = 0i32;
        let mut l428: i32 = 0i32;
        let mut l429: i32 = 0i32;
        let mut l430: i32 = 0i32;
        let mut l431: i32 = 0i32;
        let mut l432: i32 = 0i32;
        let mut l433: i32 = 0i32;
        let mut l434: i32 = 0i32;
        let mut l435: i32 = 0i32;
        let mut l436: i32 = 0i32;
        let mut l437: i32 = 0i32;
        let mut l438: i32 = 0i32;
        let mut l439: i32 = 0i32;
        let mut l440: i32 = 0i32;
        let mut l441: i32 = 0i32;
        let mut l442: i32 = 0i32;
        let mut l443: i32 = 0i32;
        let mut l444: i32 = 0i32;
        let mut l445: i32 = 0i32;
        let mut l446: i32 = 0i32;
        let mut l447: i32 = 0i32;
        let mut l448: i32 = 0i32;
        let mut l449: i32 = 0i32;
        let mut l450: i32 = 0i32;
        let mut l451: i32 = 0i32;
        let mut l452: i32 = 0i32;
        let mut l453: i32 = 0i32;
        let mut l454: i64 = 0i64;
        let mut l455: i32 = 0i32;
        let mut l456: i32 = 0i32;
        let mut l457: i32 = 0i32;
        let mut l458: i32 = 0i32;
        let mut l459: i32 = 0i32;
        let mut l460: i32 = 0i32;
        let mut l461: i32 = 0i32;
        let mut l462: i64 = 0i64;
        let mut l463: i32 = 0i32;
        let mut l464: i32 = 0i32;
        let mut l465: i32 = 0i32;
        let mut l466: i32 = 0i32;
        let mut l467: i32 = 0i32;
        let mut l468: i32 = 0i32;
        let mut l469: i32 = 0i32;
        let mut l470: i32 = 0i32;
        let mut l471: i32 = 0i32;
        let mut l472: i32 = 0i32;
        let mut l473: i32 = 0i32;
        let mut l474: i32 = 0i32;
        let mut l475: i32 = 0i32;
        let mut l476: i32 = 0i32;
        let mut l477: i32 = 0i32;
        let mut l478: i32 = 0i32;
        let mut l479: i32 = 0i32;
        let mut l480: i64 = 0i64;
        let mut l481: i32 = 0i32;
        let mut l482: i32 = 0i32;
        let mut l483: i32 = 0i32;
        let mut l484: i32 = 0i32;
        let mut l485: i32 = 0i32;
        let mut l486: i32 = 0i32;
        let mut l487: i64 = 0i64;
        let mut l488: i32 = 0i32;
        let mut l489: i32 = 0i32;
        let mut l490: i32 = 0i32;
        let mut l491: i32 = 0i32;
        let mut l492: i32 = 0i32;
        let mut l493: i32 = 0i32;
        let mut l494: i32 = 0i32;
        let mut l495: i32 = 0i32;
        let mut l496: i32 = 0i32;
        let mut l497: i32 = 0i32;
        let mut l498: i32 = 0i32;
        let mut l499: i32 = 0i32;
        let mut l500: i32 = 0i32;
        let mut l501: i32 = 0i32;
        let mut l502: i32 = 0i32;
        let mut l503: i32 = 0i32;
        let mut l504: i32 = 0i32;
        let mut l505: i32 = 0i32;
        let mut l506: i32 = 0i32;
        let mut l507: i32 = 0i32;
        let mut l508: i32 = 0i32;
        let mut l509: i32 = 0i32;
        let mut l510: i32 = 0i32;
        let mut l511: i32 = 0i32;
        let mut l512: i32 = 0i32;
        let mut l513: i32 = 0i32;
        let mut l514: i32 = 0i32;
        let mut l515: i32 = 0i32;
        let mut l516: i32 = 0i32;
        let mut l517: i32 = 0i32;
        let mut l518: i32 = 0i32;
        let mut l519: i64 = 0i64;
        let mut l520: i32 = 0i32;
        let mut l521: i32 = 0i32;
        let mut l522: i32 = 0i32;
        let mut l523: i32 = 0i32;
        let mut l524: i32 = 0i32;
        let mut l525: i32 = 0i32;
        let mut l526: i32 = 0i32;
        let mut l527: i32 = 0i32;
        let mut l528: i64 = 0i64;
        let mut l529: i32 = 0i32;
        let mut l530: i32 = 0i32;
        let mut l531: i32 = 0i32;
        let mut l532: i32 = 0i32;
        let mut l533: i32 = 0i32;
        let mut l534: i32 = 0i32;
        let mut l535: i32 = 0i32;
        let mut l536: i32 = 0i32;
        let mut l537: i32 = 0i32;
        let mut l538: i32 = 0i32;
        let mut l539: i32 = 0i32;
        let mut l540: i32 = 0i32;
        let mut l541: i32 = 0i32;
        let mut l542: i32 = 0i32;
        let mut l543: i32 = 0i32;
        let mut l544: i64 = 0i64;
        let mut l545: i32 = 0i32;
        let mut l546: i32 = 0i32;
        let mut l547: i32 = 0i32;
        let mut l548: i32 = 0i32;
        let mut l549: i32 = 0i32;
        let mut l550: i32 = 0i32;
        let mut l551: i32 = 0i32;
        let mut l552: i32 = 0i32;
        let mut l553: i32 = 0i32;
        let mut l554: i32 = 0i32;
        let mut l555: i32 = 0i32;
        let mut l556: i32 = 0i32;
        let mut l557: i32 = 0i32;
        let mut l558: i32 = 0i32;
        let mut l559: i32 = 0i32;
        let mut l560: i32 = 0i32;
        let mut l561: i32 = 0i32;
        let mut l562: i32 = 0i32;
        let mut l563: i32 = 0i32;
        let mut l564: i32 = 0i32;
        let mut l565: i32 = 0i32;
        let mut l566: i32 = 0i32;
        let mut l567: i32 = 0i32;
        let mut l568: i32 = 0i32;
        let mut l569: i32 = 0i32;
        let mut l570: i64 = 0i64;
        let mut l571: i32 = 0i32;
        let mut l572: i32 = 0i32;
        let mut l573: i32 = 0i32;
        let mut l574: i32 = 0i32;
        let mut l575: i32 = 0i32;
        let mut l576: i32 = 0i32;
        let mut l577: i32 = 0i32;
        let mut l578: i32 = 0i32;
        let mut l579: i32 = 0i32;
        let mut l580: i32 = 0i32;
        let mut l581: i32 = 0i32;
        let mut l582: i64 = 0i64;
        let mut l583: i32 = 0i32;
        let mut l584: i32 = 0i32;
        let mut l585: i32 = 0i32;
        let mut l586: i32 = 0i32;
        let mut l587: i32 = 0i32;
        let mut l588: i32 = 0i32;
        let mut l589: i32 = 0i32;
        let mut l590: i32 = 0i32;
        let mut l591: i64 = 0i64;
        let mut l592: i32 = 0i32;
        let mut l593: i32 = 0i32;
        let mut l594: i32 = 0i32;
        let mut l595: i32 = 0i32;
        let mut l596: i32 = 0i32;
        let mut l597: i32 = 0i32;
        let mut l598: i32 = 0i32;
        let mut l599: i64 = 0i64;
        let mut l600: i32 = 0i32;
        let mut l601: i32 = 0i32;
        let mut l602: i32 = 0i32;
        let mut l603: i32 = 0i32;
        let mut l604: i32 = 0i32;
        let mut l605: i32 = 0i32;
        let mut l606: i32 = 0i32;
        let mut l607: i32 = 0i32;
        let mut l608: i64 = 0i64;
        let mut l609: i32 = 0i32;
        let mut l610: i32 = 0i32;
        let mut l611: i32 = 0i32;
        let mut l612: i32 = 0i32;
        let mut l613: i32 = 0i32;
        let mut l614: i32 = 0i32;
        let mut l615: i32 = 0i32;
        let mut l616: i32 = 0i32;
        let mut l617: i32 = 0i32;
        let mut l618: i32 = 0i32;
        let mut l619: i64 = 0i64;
        let mut l620: i32 = 0i32;
        let mut l621: i32 = 0i32;
        let mut l622: i32 = 0i32;
        let mut l623: i32 = 0i32;
        let mut l624: i32 = 0i32;
        let mut l625: i32 = 0i32;
        let mut l626: i64 = 0i64;
        let mut l627: i64 = 0i64;
        let mut l628: i32 = 0i32;
        let mut l629: i32 = 0i32;
        let mut l630: i32 = 0i32;
        let mut l631: i32 = 0i32;
        let mut l632: i32 = 0i32;
        let mut l633: i32 = 0i32;
        let mut l634: i32 = 0i32;
        let mut l635: i32 = 0i32;
        let mut l636: i32 = 0i32;
        let mut l637: i32 = 0i32;
        let mut l638: i32 = 0i32;
        let mut l639: i32 = 0i32;
        let mut l640: i32 = 0i32;
        let mut l641: i32 = 0i32;
        let mut l642: i32 = 0i32;
        let mut l643: i32 = 0i32;
        let mut l644: i32 = 0i32;
        let mut l645: i32 = 0i32;
        let mut l646: i32 = 0i32;
        let mut l647: i32 = 0i32;
        let mut l648: i32 = 0i32;
        let mut l649: i32 = 0i32;
        let mut l650: i32 = 0i32;
        let mut l651: i32 = 0i32;
        let mut l652: i32 = 0i32;
        let mut l653: i32 = 0i32;
        let mut l654: i32 = 0i32;
        let mut l655: i32 = 0i32;
        let mut l656: i32 = 0i32;
        let mut l657: i32 = 0i32;
        let mut l658: i32 = 0i32;
        let mut l659: i32 = 0i32;
        let mut l660: i32 = 0i32;
        let mut l661: i32 = 0i32;
        let mut l662: i32 = 0i32;
        let mut l663: i32 = 0i32;
        let mut l664: i32 = 0i32;
        let mut l665: i32 = 0i32;
        let mut l666: i32 = 0i32;
        let mut l667: i32 = 0i32;
        let mut l668: i64 = 0i64;
        let mut l669: i32 = 0i32;
        let mut l670: i32 = 0i32;
        let mut l671: i32 = 0i32;
        let mut l672: i32 = 0i32;
        let mut l673: i32 = 0i32;
        let mut l674: i32 = 0i32;
        let mut l675: i32 = 0i32;
        let mut l676: i32 = 0i32;
        let mut l677: i32 = 0i32;
        let mut l678: i64 = 0i64;
        let mut l679: i32 = 0i32;
        let mut l680: i32 = 0i32;
        let mut l681: i32 = 0i32;
        let mut l682: i32 = 0i32;
        let mut l683: i32 = 0i32;
        let mut l684: i32 = 0i32;
        let mut l685: i32 = 0i32;
        let mut l686: i32 = 0i32;
        let mut l687: i32 = 0i32;
        let mut l688: i32 = 0i32;
        let mut l689: i64 = 0i64;
        let mut l690: i32 = 0i32;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
        l6 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 28u32)?;
        l7 = s_i32_0;
        l8 = l4;
        l9 = 0i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                l10 = 2i32;
                let __t0 = l10;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
            } else {
            }
        }
        l11 = l4;
        l12 = 1i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
        'blk_2: {
            if s_i32_0 != 0 {
                l13 = l5;
                l14 = 65535i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
                l15 = s_i32_0;
                let __t1 = l15;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
            } else {
            }
        }
        l16 = l4;
        l17 = 2i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
        'blk_3: {
            if s_i32_0 != 0 {
                l18 = 16i32;
                l19 = 3i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l19, host)?;
                l20 = s_i32_0;
                let __t2 = l18;
                let __t3 = l20;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t2, __t3);
            } else {
            }
        }
        l21 = l4;
        l22 = 3i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
        'blk_4: {
            if s_i32_0 != 0 {
                l23 = 14i32;
                let __t4 = l23;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
            } else {
            }
        }
        l24 = l4;
        l25 = 4i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l24, l25, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                l26 = 12i32;
                let __t5 = l26;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
            } else {
            }
        }
        l27 = l4;
        l28 = 5i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l27, l28, host)?;
        'blk_6: {
            if s_i32_0 != 0 {
                l29 = 15i32;
                let __t6 = l29;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
            } else {
            }
        }
        l30 = l4;
        l31 = 6i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l31, host)?;
        'blk_7: {
            if s_i32_0 != 0 {
                l32 = 16i32;
                l33 = l0;
                l34 = l1;
                l35 = 1i32;
                l36 = l6;
                l37 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
                l38 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l33, l34, l35, l38, host)?;
                l39 = s_i32_0;
                let __t7 = l32;
                let __t8 = l39;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t7, __t8);
            } else {
            }
        }
        l40 = l4;
        l41 = 7i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l40, l41, host)?;
        'blk_8: {
            if s_i32_0 != 0 {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l7, host)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                l42 = s_i32_0;
                l43 = 0i32;
                l44 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_11: {
                            l49 = l0;
                            l50 = l1;
                            l51 = l2;
                            l52 = l48;
                            vm.enter_call()?;
                            let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l49, l50, l51, l52, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l53 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                            l54 = s_i32_0;
                            l55 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l54, l55, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l43 = 1i32;
                                } else {
                                }
                            }
                            l56 = l42;
                            l57 = l53;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l56, l57, host)?;
                        }
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                'blk_13: {
                    if l43 != 0 {
                        l58 = 1i32;
                        let __t9 = l58;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t9);
                    } else {
                        l59 = 18i32;
                        l60 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l42, host)?;
                        l61 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                        ops::i32_store(vm, 0, l62, 4u32, l60)?;
                        ops::i32_store(vm, 0, l62, 8u32, l61)?;
                        l63 = l62;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l64 = l4;
        l65 = 8i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l64, l65, host)?;
        'blk_14: {
            if s_i32_0 != 0 {
                l66 = l0;
                l67 = l1;
                l68 = l2;
                l69 = l7;
                l70 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l69, l70, host)?;
                l71 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l66, l67, l68, l71, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l72 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l73 = s_i32_0;
                l74 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l73, l74, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        l75 = 1i32;
                        let __t10 = l75;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t10);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l76 = s_i32_0;
                l77 = 18i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l76, l77, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                        l78 = s_i32_0;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l5, host)?;
                        l79 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l78, l79, host)?;
                        l80 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l81 = s_i32_0;
                l82 = 21i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l81, l82, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
                        l83 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                        l84 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l83, l84, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        l85 = s_i32_0;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l5, host)?;
                        l86 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l85, l86, host)?;
                        l87 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l87));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l88 = l4;
        vm.deduct_1(host)?;
        l89 = 9i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l88, l89, host)?;
        'blk_18: {
            if s_i32_0 != 0 {
                l90 = l0;
                l91 = l1;
                l92 = l2;
                l93 = l7;
                l94 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l93, l94, host)?;
                l95 = s_i32_0;
                let __t11 = l90;
                let __t12 = l91;
                let __t13 = l92;
                let __t14 = l95;
                l0 = __t11;
                l1 = __t12;
                l2 = __t13;
                l3 = __t14;
                continue 'self_tail;
            } else {
            }
        }
        l96 = l4;
        l97 = 10i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l96, l97, host)?;
        'blk_19: {
            if s_i32_0 != 0 {
                l98 = 17i32;
                l99 = l0;
                l100 = l1;
                l101 = 1i32;
                l102 = l6;
                l103 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l102, l103, host)?;
                l104 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l99, l100, l101, l104, host)?;
                l105 = s_i32_0;
                let __t15 = l98;
                let __t16 = l105;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t15, __t16);
            } else {
            }
        }
        l106 = l4;
        l107 = 11i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l106, l107, host)?;
        'blk_20: {
            if s_i32_0 != 0 {
                l108 = l0;
                l109 = l1;
                l110 = l2;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l111 = s_i32_0;
                let __t17 = l108;
                let __t18 = l109;
                let __t19 = l110;
                let __t20 = l111;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 14usize, __t17, __t18, __t19, __t20);
            } else {
            }
        }
        l112 = l4;
        l113 = 12i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l112, l113, host)?;
        'blk_21: {
            if s_i32_0 != 0 {
                l114 = l4;
                l115 = 15i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l114, l115, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_22: {
            if s_i32_0 != 0 {
                l116 = 0i32;
                let __t21 = l116;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t21);
            } else {
            }
        }
        l117 = l4;
        l118 = 16i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l117, l118, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l7, host)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                l119 = s_i32_0;
                l120 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                l121 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                l122 = s_i32_0;
                l123 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l123, l122) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l121, ops::i32_mul(l123, 4i32)), 0u32)?;
                        l124 = s_i32_0;
                        'blk_26: {
                            l125 = l119;
                            l126 = l0;
                            l127 = l1;
                            l128 = l2;
                            l129 = l124;
                            vm.enter_call()?;
                            let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l126, l127, l128, l129, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l130 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l125, l130, host)?;
                        }
                        l123 = ops::i32_add(l123, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
                l131 = l0;
                l132 = l1;
                l133 = l2;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l134 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l119, host)?;
                l135 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l131, l132, l133, l134, l135, host)?;
                l136 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l136, 8u32)?;
                l137 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
            } else {
            }
        }
        l138 = l4;
        l139 = 17i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l138, l139, host)?;
        'blk_27: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                l140 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l141 = s_i32_0;
                l142 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                l143 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                l144 = s_i32_0;
                l145 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l145, l144) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
                        l146 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                            l147 = s_i32_0;
                            l148 = 15i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l147, l148, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l146, 40u32)?;
                                    l149 = s_i32_0;
                                    l150 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l149, l150, host)?;
                                    l151 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 16u32)?;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                                    l152 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 16u32)?;
                                    l153 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l153, 0u32)?;
                                    l154 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
                                    l155 = s_i32_0;
                                    l156 = 0i32;
                                    'blk_32: {
                                        'blk_33: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l156, l155) != 0 {
                                                break 'blk_32;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l154, ops::i32_mul(l156, 4i32)), 0u32)?;
                                            l157 = s_i32_0;
                                            'blk_34: {
                                                l158 = l152;
                                                l159 = l0;
                                                l160 = l1;
                                                l161 = 1i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
                                                l162 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l159, l160, l161, l162, host)?;
                                                l163 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l158, l163, host)?;
                                            }
                                            l156 = ops::i32_add(l156, 1i32);
                                            continue 'blk_33;
                                            break 'blk_33;
                                        }
                                    }
                                    l164 = l141;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 12u32)?;
                                    l165 = s_i32_0;
                                    l166 = l0;
                                    l167 = l1;
                                    l168 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                                    l169 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l166, l167, l168, l169, host)?;
                                    l170 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l152, host)?;
                                    l171 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                    l172 = s_i32_0;
                                    ops::i32_store(vm, 0, l172, 0u32, l165)?;
                                    ops::i32_store(vm, 0, l172, 4u32, l170)?;
                                    ops::i32_store(vm, 0, l172, 8u32, l171)?;
                                    l173 = l172;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l174 = s_i32_0;
                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                    ops::i32_store(vm, 0, l174, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 16u32, l173)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l164, l175, host)?;
                                    l141 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l145 = ops::i32_add(l145, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
                l177 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l177, host)?;
                l176 = s_i32_0;
                l178 = 0i32;
                l179 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l179, 0u32)?;
                l180 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
                l181 = s_i32_0;
                l182 = 0i32;
                'blk_35: {
                    'blk_36: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l182, l181) != 0 {
                            break 'blk_35;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l180, ops::i32_mul(l182, 4i32)), 0u32)?;
                        l183 = s_i32_0;
                        'blk_37: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l183, 0u32)?;
                            l184 = s_i32_0;
                            l185 = l184;
                            l186 = 12i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l185, l186, host)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l187 = l184;
                                    l188 = 13i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l187, l188, host)?;
                                }
                            }
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    l189 = l0;
                                    l190 = l1;
                                    l191 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 24u32)?;
                                    l192 = s_i32_0;
                                    l193 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l192, l193, host)?;
                                    l194 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l189, l190, l191, l194, host)?;
                                    l195 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 28u32)?;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                                    l196 = s_i64_0;
                                    l197 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l196, l197, host)?;
                                    'blk_40: {
                                        if s_i32_0 != 0 {
                                            l198 = l0;
                                            l199 = l1;
                                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            l200 = s_i32_0;
                                            l201 = l140;
                                            l202 = l141;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                            l203 = s_i32_0;
                                            ops::i32_store(vm, 0, l203, 0u32, l200)?;
                                            ops::i32_store(vm, 0, l203, 4u32, l201)?;
                                            ops::i32_store(vm, 0, l203, 8u32, l202)?;
                                            l204 = l203;
                                            s_i32_0 = ops::i32_load(vm, 0, l183, 28u32)?;
                                            l205 = s_i32_0;
                                            l206 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l205, l206, host)?;
                                            l207 = s_i32_0;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l198, l199, l204, l207, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l208 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l208, 0u32)?;
                                            l209 = s_i32_0;
                                            l210 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l209, l210, host)?;
                                            'blk_41: {
                                                if s_i32_0 != 0 {
                                                    l178 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l211 = l140;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 12u32)?;
                                    l212 = s_i32_0;
                                    l213 = l195;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                    l214 = s_i32_0;
                                    ops::i32_store(vm, 0, l214, 0u32, l212)?;
                                    ops::i32_store(vm, 0, l214, 4u32, l213)?;
                                    l215 = l214;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l216 = s_i32_0;
                                    ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                                    ops::i32_store(vm, 0, l216, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 16u32, l215)?;
                                    l217 = l216;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l211, l217, host)?;
                                    l140 = s_i32_0;
                                    l218 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l218, host)?;
                                    l176 = s_i32_0;
                                } else {
                                    l219 = l0;
                                    l220 = l1;
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    l221 = s_i32_0;
                                    l222 = l140;
                                    l223 = l141;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                    l224 = s_i32_0;
                                    ops::i32_store(vm, 0, l224, 0u32, l221)?;
                                    ops::i32_store(vm, 0, l224, 4u32, l222)?;
                                    ops::i32_store(vm, 0, l224, 8u32, l223)?;
                                    l225 = l224;
                                    l226 = l183;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l219, l220, l225, l226, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l227 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l227, 0u32)?;
                                    l228 = s_i32_0;
                                    l229 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l228, l229, host)?;
                                    'blk_42: {
                                        if s_i32_0 != 0 {
                                            l178 = 1i32;
                                        } else {
                                        }
                                    }
                                    l176 = l227;
                                }
                            }
                        }
                        l182 = ops::i32_add(l182, 1i32);
                        continue 'blk_36;
                        break 'blk_36;
                    }
                }
                'blk_43: {
                    if l178 != 0 {
                        l230 = 1i32;
                        let __t22 = l230;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t22);
                    } else {
                        l231 = l176;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l231));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l232 = l4;
        l233 = 18i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l232, l233, host)?;
        'blk_44: {
            if s_i32_0 != 0 {
                l234 = l0;
                l235 = l1;
                l236 = l2;
                l237 = l7;
                l238 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l237, l238, host)?;
                l239 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l234, l235, l236, l239, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l240 = s_i32_0;
                l241 = l0;
                l242 = l1;
                l243 = l2;
                l244 = l7;
                l245 = 1i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l244, l245, host)?;
                l246 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l241, l242, l243, l246, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l247 = s_i32_0;
                l248 = l0;
                l249 = l1;
                l250 = l2;
                l251 = l7;
                l252 = 2i64;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l251, l252, host)?;
                l253 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l248, l249, l250, l253, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l254 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l240, 0u32)?;
                l255 = s_i32_0;
                l256 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l255, l256, host)?;
                'blk_45: {
                    if s_i32_0 != 0 {
                        l257 = 1i32;
                        let __t23 = l257;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t23);
                    } else {
                    }
                }
                l258 = l247;
                l259 = l254;
                let __t24 = l258;
                let __t25 = l259;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 20usize, __t24, __t25);
            } else {
            }
        }
        l260 = l4;
        l261 = 19i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l260, l261, host)?;
        'blk_46: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l262 = l4;
                l263 = 20i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l262, l263, host)?;
            }
        }
        'blk_47: {
            if s_i32_0 != 0 {
                l264 = 0i32;
                let __t26 = l264;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t26);
            } else {
            }
        }
        l265 = l4;
        l266 = 21i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l265, l266, host)?;
        'blk_48: {
            if s_i32_0 != 0 {
                l267 = l4;
                l268 = 23i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l267, l268, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_49: {
            if s_i32_0 != 0 {
                l269 = 1i32;
                let __t27 = l269;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t27);
            } else {
            }
        }
        l270 = l4;
        l271 = 24i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l270, l271, host)?;
        'blk_50: {
            if s_i32_0 != 0 {
                l272 = 0i32;
                let __t28 = l272;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t28);
            } else {
            }
        }
        vm.deduct_1(host)?;
        l273 = l4;
        l274 = 25i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l273, l274, host)?;
        'blk_51: {
            if s_i32_0 != 0 {
                l275 = l0;
                l276 = l1;
                l277 = l2;
                l278 = l7;
                l279 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l278, l279, host)?;
                l280 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l275, l276, l277, l280, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l281 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
                l282 = s_i32_0;
                l283 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l282, l283, host)?;
                'blk_52: {
                    if s_i32_0 != 0 {
                        l284 = 1i32;
                        let __t29 = l284;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t29);
                    } else {
                    }
                }
                l285 = l5;
                l286 = 2524i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l285, l286, host)?;
                'blk_53: {
                    if s_i32_0 != 0 {
                        l287 = l281;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l287));
                    } else {
                    }
                }
                l288 = l5;
                l289 = 2529i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l288, l289, host)?;
                'blk_54: {
                    if s_i32_0 != 0 {
                        l290 = l5;
                        l291 = 2531i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l290, l291, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_55: {
                    if s_i32_0 != 0 {
                        l292 = 5i32;
                        let __t30 = l292;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t30);
                    } else {
                    }
                }
                l293 = l5;
                l294 = 2532i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l293, l294, host)?;
                'blk_56: {
                    if s_i32_0 != 0 {
                        l295 = 2i32;
                        let __t31 = l295;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t31);
                    } else {
                    }
                }
                l296 = l5;
                l297 = 2543i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l296, l297, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l298 = l5;
                        l299 = 2572i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l298, l299, host)?;
                    }
                }
                'blk_58: {
                    if s_i32_0 != 0 {
                        l300 = 7i32;
                        let __t32 = l300;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t32);
                    } else {
                    }
                }
                l301 = l5;
                l302 = 2559i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l301, l302, host)?;
                'blk_59: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
                        l303 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l303, host)?;
                        'blk_60: {
                            if s_i32_0 != 0 {
                                l304 = 20i32;
                                l305 = l281;
                                let __t33 = l304;
                                let __t34 = l305;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t33, __t34);
                            } else {
                                s_i32_0 = l281;
                            }
                        }
                        l306 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l306));
                    } else {
                    }
                }
                l307 = l5;
                l308 = 2566i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l307, l308, host)?;
                'blk_61: {
                    if s_i32_0 != 0 {
                        l309 = l5;
                        l310 = 2569i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l309, l310, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_62: {
                    if s_i32_0 != 0 {
                        l311 = 2i32;
                        let __t35 = l311;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t35);
                    } else {
                    }
                }
                l312 = l5;
                l313 = 2585i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l312, l313, host)?;
                'blk_63: {
                    if s_i32_0 != 0 {
                        l314 = 16i32;
                        s_i32_0 = ops::i32_load(vm, 0, l281, 8u32)?;
                        l315 = s_i32_0;
                        l316 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l315, l316, host)?;
                        l317 = s_i32_0;
                        let __t36 = l314;
                        let __t37 = l317;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t36, __t37);
                    } else {
                    }
                }
                l318 = l5;
                l319 = 2610i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l318, l319, host)?;
                'blk_64: {
                    if s_i32_0 != 0 {
                        l320 = 12i32;
                        let __t38 = l320;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t38);
                    } else {
                    }
                }
                l321 = l5;
                l322 = 2611i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l321, l322, host)?;
                'blk_65: {
                    if s_i32_0 != 0 {
                        l323 = 9i32;
                        let __t39 = l323;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t39);
                    } else {
                    }
                }
                l324 = l5;
                l325 = 2612i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l324, l325, host)?;
                'blk_66: {
                    if s_i32_0 != 0 {
                        l326 = 20i32;
                        l327 = 13i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l327, host)?;
                        l328 = s_i32_0;
                        let __t40 = l326;
                        let __t41 = l328;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t40, __t41);
                    } else {
                    }
                }
                l329 = l5;
                l330 = 2613i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l329, l330, host)?;
                'blk_67: {
                    if s_i32_0 != 0 {
                        l331 = 14i32;
                        let __t42 = l331;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t42);
                    } else {
                    }
                }
                l332 = l5;
                l333 = 2616i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l332, l333, host)?;
                'blk_68: {
                    if s_i32_0 != 0 {
                        l334 = 20i32;
                        l335 = l281;
                        let __t43 = l334;
                        let __t44 = l335;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t43, __t44);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l336 = l4;
        l337 = 26i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l336, l337, host)?;
        'blk_69: {
            if s_i32_0 != 0 {
                l338 = l0;
                l339 = l1;
                l340 = l2;
                vm.deduct_1(host)?;
                l341 = l7;
                l342 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l341, l342, host)?;
                l343 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l338, l339, l340, l343, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l344 = s_i32_0;
                l345 = l0;
                l346 = l1;
                l347 = l2;
                l348 = l7;
                l349 = 1i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l348, l349, host)?;
                l350 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l345, l346, l347, l350, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l351 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                l352 = s_i32_0;
                l353 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l352, l353, host)?;
                'blk_70: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                        l354 = s_i32_0;
                        l355 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l354, l355, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_71: {
                    if s_i32_0 != 0 {
                        l356 = 1i32;
                        let __t45 = l356;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t45);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                l357 = s_i32_0;
                l358 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l357, l358, host)?;
                'blk_72: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l351;
                    } else {
                        s_i32_0 = l344;
                    }
                }
                l359 = s_i32_0;
                l360 = l5;
                l361 = 2518i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l360, l361, host)?;
                'blk_73: {
                    if s_i32_0 != 0 {
                        l362 = l5;
                        l363 = 2523i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l362, l363, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_74: {
                    if s_i32_0 != 0 {
                        l364 = l359;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l364));
                    } else {
                    }
                }
                l365 = l5;
                l366 = 2527i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l365, l366, host)?;
                'blk_75: {
                    if s_i32_0 != 0 {
                        l367 = l5;
                        l368 = 2528i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l367, l368, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_76: {
                    if s_i32_0 != 0 {
                        l369 = l344;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l369));
                    } else {
                    }
                }
                l370 = l5;
                l371 = 2533i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l370, l371, host)?;
                'blk_77: {
                    if s_i32_0 != 0 {
                        l372 = l5;
                        l373 = 2540i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l372, l373, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_78: {
                    if s_i32_0 != 0 {
                        l374 = 2i32;
                        let __t46 = l374;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t46);
                    } else {
                    }
                }
                l375 = l5;
                l376 = 2546i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l375, l376, host)?;
                'blk_79: {
                    if s_i32_0 != 0 {
                        l377 = l359;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l377));
                    } else {
                    }
                }
                l378 = l5;
                l379 = 2553i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l378, l379, host)?;
                'blk_80: {
                    if s_i32_0 != 0 {
                        l380 = l5;
                        l381 = 2555i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l380, l381, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_81: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l359, 0u32)?;
                        l382 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l382, host)?;
                        'blk_82: {
                            if s_i32_0 != 0 {
                                l383 = 20i32;
                                l384 = l359;
                                let __t47 = l383;
                                let __t48 = l384;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t47, __t48);
                            } else {
                                s_i32_0 = l359;
                            }
                        }
                        l385 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l385));
                    } else {
                    }
                }
                l386 = l5;
                l387 = 2556i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l386, l387, host)?;
                'blk_83: {
                    if s_i32_0 != 0 {
                        l388 = l5;
                        l389 = 2558i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l388, l389, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_84: {
                    if s_i32_0 != 0 {
                        l390 = 20i32;
                        l391 = l359;
                        let __t49 = l390;
                        let __t50 = l391;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t49, __t50);
                    } else {
                    }
                }
                l392 = l5;
                l393 = 2560i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l392, l393, host)?;
                'blk_85: {
                    if s_i32_0 != 0 {
                        l394 = l5;
                        l395 = 2561i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l394, l395, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_86: {
                    if s_i32_0 != 0 {
                        l396 = 20i32;
                        l397 = l344;
                        let __t51 = l396;
                        let __t52 = l397;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t51, __t52);
                    } else {
                    }
                }
                l398 = l5;
                l399 = 2563i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l398, l399, host)?;
                'blk_87: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l400 = s_i32_0;
                        l401 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l400, l401, host)?;
                        'blk_88: {
                            if s_i32_0 != 0 {
                                l402 = 1i32;
                                let __t53 = l402;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t53);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l403 = s_i32_0;
                        l404 = 13i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l403, l404, host)?;
                        'blk_89: {
                            if s_i32_0 != 0 {
                                l405 = 19i32;
                                l406 = 12i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l406, host)?;
                                l407 = s_i32_0;
                                let __t54 = l405;
                                let __t55 = l407;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t54, __t55);
                            } else {
                            }
                        }
                        vm.deduct_1(host)?;
                        l408 = 19i32;
                        s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                        l409 = s_i32_0;
                        l410 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l409, l410, host)?;
                        l411 = s_i32_0;
                        let __t56 = l408;
                        let __t57 = l411;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t56, __t57);
                    } else {
                    }
                }
                l412 = l5;
                l413 = 2570i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l412, l413, host)?;
                'blk_90: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l414 = s_i32_0;
                        l415 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l414, l415, host)?;
                        'blk_91: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l351;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                                l416 = s_i32_0;
                                l417 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l416, l417, host)?;
                            }
                        }
                        l418 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l418));
                    } else {
                    }
                }
                l419 = l5;
                l420 = 2571i32;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l419, l420, host)?;
                'blk_92: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l421 = s_i32_0;
                        l422 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l421, l422, host)?;
                        'blk_93: {
                            if s_i32_0 != 0 {
                                l423 = 1i32;
                                let __t58 = l423;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t58);
                            } else {
                                l424 = 20i32;
                                s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                                l425 = s_i32_0;
                                l426 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l425, l426, host)?;
                                l427 = s_i32_0;
                                let __t59 = l424;
                                let __t60 = l427;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t59, __t60);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l428 = l5;
                l429 = 2581i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l428, l429, host)?;
                'blk_94: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                        l430 = s_i32_0;
                        l431 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l430, l431, host)?;
                        'blk_95: {
                            if s_i32_0 != 0 {
                                l432 = 1i32;
                                let __t61 = l432;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t61);
                            } else {
                                l433 = 17i32;
                                l434 = l351;
                                let __t62 = l433;
                                let __t63 = l434;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t62, __t63);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l435 = l5;
                l436 = 2582i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l435, l436, host)?;
                'blk_96: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l437 = l5;
                        l438 = 2583i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l437, l438, host)?;
                    }
                }
                'blk_97: {
                    if s_i32_0 != 0 {
                        l439 = 0i32;
                        let __t64 = l439;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t64);
                    } else {
                    }
                }
                l440 = l5;
                l441 = 2609i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l440, l441, host)?;
                'blk_98: {
                    if s_i32_0 != 0 {
                        l442 = 20i32;
                        l443 = 11i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l443, host)?;
                        l444 = s_i32_0;
                        let __t65 = l442;
                        let __t66 = l444;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t65, __t66);
                    } else {
                    }
                }
                l445 = l5;
                l446 = 2614i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l445, l446, host)?;
                'blk_99: {
                    if s_i32_0 != 0 {
                        l447 = 16i32;
                        l448 = l359;
                        let __t67 = l447;
                        let __t68 = l448;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t67, __t68);
                    } else {
                    }
                }
                l449 = l5;
                l450 = 2615i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l449, l450, host)?;
                'blk_100: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l451 = s_i32_0;
                        l452 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l451, l452, host)?;
                        'blk_101: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l351, 8u32)?;
                                l453 = s_i32_0;
                                l454 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l453, l454, host)?;
                            } else {
                                s_i32_0 = l344;
                            }
                        }
                        l455 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l455));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l456 = l4;
        l457 = 27i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l456, l457, host)?;
        vm.deduct_1(host)?;
        'blk_102: {
            if s_i32_0 != 0 {
                l458 = l0;
                l459 = l1;
                l460 = l2;
                l461 = l7;
                l462 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l461, l462, host)?;
                l463 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l458, l459, l460, l463, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l464 = s_i32_0;
                l465 = l5;
                l466 = 2564i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l465, l466, host)?;
                'blk_103: {
                    if s_i32_0 != 0 {
                        l467 = 19i32;
                        l468 = l464;
                        let __t69 = l467;
                        let __t70 = l468;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t69, __t70);
                    } else {
                    }
                }
                l469 = l5;
                l470 = 2565i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l469, l470, host)?;
                'blk_104: {
                    if s_i32_0 != 0 {
                        l471 = 20i32;
                        l472 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l472, host)?;
                        l473 = s_i32_0;
                        let __t71 = l471;
                        let __t72 = l473;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t71, __t72);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l474 = l4;
        l475 = 28i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l474, l475, host)?;
        'blk_105: {
            if s_i32_0 != 0 {
                l476 = l0;
                l477 = l1;
                l478 = l2;
                l479 = l7;
                l480 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l479, l480, host)?;
                l481 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l476, l477, l478, l481, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l482 = s_i32_0;
                l483 = l0;
                l484 = l1;
                l485 = 1i32;
                l486 = l6;
                l487 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l486, l487, host)?;
                l488 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l483, l484, l485, l488, host)?;
                l489 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l482, 0u32)?;
                l490 = s_i32_0;
                l491 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l490, l491, host)?;
                'blk_106: {
                    if s_i32_0 != 0 {
                        l492 = 1i32;
                        let __t73 = l492;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t73);
                    } else {
                    }
                }
                l493 = l482;
                l494 = l489;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l493, l494, host)?;
                'blk_107: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l489;
                    } else {
                        l495 = 20i32;
                        l496 = l489;
                        let __t74 = l495;
                        let __t75 = l496;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t74, __t75);
                    }
                }
                l497 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l497));
            } else {
            }
        }
        l498 = l4;
        l499 = 29i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l498, l499, host)?;
        'blk_108: {
            if s_i32_0 != 0 {
                l500 = l0;
                l501 = l1;
                l502 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l503 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l500, l501, l502, l503, host)?;
                l504 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l504, 0u32)?;
                l505 = s_i32_0;
                l506 = 22i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l505, l506, host)?;
                'blk_109: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l507 = 22i32;
                s_i32_0 = ops::i32_load(vm, 0, l504, 4u32)?;
                l508 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                l509 = s_i32_0;
                ops::i32_store(vm, 0, l509, 0u32, ops::i32_add(l509, 16i32))?;
                ops::i32_store(vm, 0, l509, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l509, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l509, 12u32, 1i32)?;
                l510 = l509;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                l511 = s_i32_0;
                ops::i32_store8(vm, 0, l511, 0u32, l507)?;
                ops::i32_store(vm, 0, l511, 4u32, l508)?;
                ops::i32_store(vm, 0, l511, 8u32, l510)?;
                l512 = l511;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l512));
            } else {
            }
        }
        l513 = l4;
        l514 = 30i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l513, l514, host)?;
        'blk_110: {
            if s_i32_0 != 0 {
                l515 = l0;
                l516 = l1;
                l517 = l2;
                l518 = l7;
                l519 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l518, l519, host)?;
                l520 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l515, l516, l517, l520, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l521 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l521, 0u32)?;
                l522 = s_i32_0;
                l523 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l522, l523, host)?;
                'blk_111: {
                    if s_i32_0 != 0 {
                        l524 = 1i32;
                        let __t76 = l524;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t76);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l521, 0u32)?;
                l525 = s_i32_0;
                l526 = 22i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l525, l526, host)?;
                vm.deduct_1(host)?;
                'blk_112: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                l527 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l521, 4u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                l528 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l527, l528, host)?;
                l529 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l529, 16u32)?;
                l530 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l530, 0u32)?;
                l531 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l530, 4u32)?;
                l532 = s_i32_0;
                l533 = 0i32;
                'blk_113: {
                    'blk_114: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l533, l532) != 0 {
                            break 'blk_113;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l531, ops::i32_mul(l533, 4i32)), 0u32)?;
                        l534 = s_i32_0;
                        'blk_115: {
                            s_i32_0 = ops::i32_load(vm, 0, l534, 0u32)?;
                            l535 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
                            l536 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l535, l536, host)?;
                            'blk_116: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l534, 4u32)?;
                                    l537 = s_i32_0;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l537));
                                } else {
                                }
                            }
                        }
                        l533 = ops::i32_add(l533, 1i32);
                        continue 'blk_114;
                        break 'blk_114;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l538 = l4;
        l539 = 31i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l538, l539, host)?;
        'blk_117: {
            if s_i32_0 != 0 {
                l540 = l0;
                l541 = l1;
                l542 = l2;
                l543 = l7;
                l544 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l543, l544, host)?;
                l545 = s_i32_0;
                let __t77 = l540;
                let __t78 = l541;
                let __t79 = l542;
                let __t80 = l545;
                l0 = __t77;
                l1 = __t78;
                l2 = __t79;
                l3 = __t80;
                continue 'self_tail;
            } else {
            }
        }
        l546 = l4;
        l547 = 32i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l546, l547, host)?;
        'blk_118: {
            if s_i32_0 != 0 {
                l548 = l0;
                l549 = l1;
                l550 = 1i32;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l551 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l548, l549, l550, l551, host)?;
                l552 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l552, 0u32)?;
                l553 = s_i32_0;
                l554 = 24i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l553, l554, host)?;
                'blk_119: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l555 = 24i32;
                s_i32_0 = ops::i32_load(vm, 0, l552, 4u32)?;
                l556 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                l557 = s_i32_0;
                ops::i32_store(vm, 0, l557, 0u32, ops::i32_add(l557, 16i32))?;
                ops::i32_store(vm, 0, l557, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l557, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l557, 12u32, 1i32)?;
                l558 = l557;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                l559 = s_i32_0;
                ops::i32_store8(vm, 0, l559, 0u32, l555)?;
                ops::i32_store(vm, 0, l559, 4u32, l556)?;
                ops::i32_store(vm, 0, l559, 8u32, l558)?;
                l560 = l559;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l560));
            } else {
            }
        }
        l561 = l4;
        l562 = 33i32;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l561, l562, host)?;
        'blk_120: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l563 = l4;
                l564 = 34i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l563, l564, host)?;
            }
        }
        'blk_121: {
            if s_i32_0 != 0 {
                l565 = 19i32;
                l566 = l0;
                l567 = l1;
                l568 = 1i32;
                l569 = l6;
                l570 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l569, l570, host)?;
                l571 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l566, l567, l568, l571, host)?;
                l572 = s_i32_0;
                let __t81 = l565;
                let __t82 = l572;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t81, __t82);
            } else {
            }
        }
        l573 = l4;
        l574 = 35i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l573, l574, host)?;
        'blk_122: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l575 = l4;
                l576 = 36i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l575, l576, host)?;
            }
        }
        'blk_123: {
            if s_i32_0 != 0 {
                l577 = 20i32;
                l578 = l0;
                l579 = l1;
                l580 = 1i32;
                l581 = l6;
                l582 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l581, l582, host)?;
                l583 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l578, l579, l580, l583, host)?;
                l584 = s_i32_0;
                let __t83 = l577;
                let __t84 = l584;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t83, __t84);
            } else {
            }
        }
        l585 = l4;
        l586 = 37i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l585, l586, host)?;
        'blk_124: {
            if s_i32_0 != 0 {
                l587 = l0;
                l588 = l1;
                l589 = 1i32;
                l590 = l6;
                l591 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l590, l591, host)?;
                l592 = s_i32_0;
                let __t85 = l587;
                let __t86 = l588;
                let __t87 = l589;
                let __t88 = l592;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t85, __t86, __t87, __t88);
            } else {
            }
        }
        l593 = l4;
        l594 = 38i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l593, l594, host)?;
        'blk_125: {
            if s_i32_0 != 0 {
                l595 = l0;
                l596 = l1;
                l597 = l2;
                l598 = l7;
                l599 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l598, l599, host)?;
                l600 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l595, l596, l597, l600, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l601 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l601, 0u32)?;
                l602 = s_i32_0;
                l603 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l602, l603, host)?;
                'blk_126: {
                    if s_i32_0 != 0 {
                        l604 = 1i32;
                        let __t89 = l604;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t89);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l601, 0u32)?;
                l605 = s_i32_0;
                l606 = 23i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l605, l606, host)?;
                'blk_127: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                l607 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l601, 4u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                l608 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l607, l608, host)?;
                l609 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l609, 5u32)?;
                'blk_128: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l609, 0u32)?;
                        l610 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                        l611 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l610, l611, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_129: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l609, 16u32)?;
                l612 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l612));
            } else {
            }
        }
        l613 = l4;
        l614 = 39i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l613, l614, host)?;
        'blk_130: {
            if s_i32_0 != 0 {
                l615 = l0;
                l616 = l1;
                l617 = l2;
                l618 = l7;
                l619 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l618, l619, host)?;
                l620 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l615, l616, l617, l620, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l621 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l621, 0u32)?;
                l622 = s_i32_0;
                l623 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l622, l623, host)?;
                'blk_131: {
                    if s_i32_0 != 0 {
                        l624 = 1i32;
                        let __t90 = l624;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t90);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
                l625 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l625, host)?;
                l626 = s_i64_0;
                l627 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 31usize, l626, l627, host)?;
                'blk_132: {
                    if s_i32_0 != 0 {
                        l628 = l5;
                        l629 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l628, l629, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_133: {
                    if s_i32_0 != 0 {
                        l630 = 1i32;
                        let __t91 = l630;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t91);
                    } else {
                    }
                }
                l632 = 1i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l632, host)?;
                l631 = s_i32_0;
                l633 = l625;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load(vm, 0, l633, 0u32)?;
                l634 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l633, 4u32)?;
                l635 = s_i32_0;
                l636 = 0i32;
                'blk_134: {
                    'blk_135: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l636, l635) != 0 {
                            break 'blk_134;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l634, ops::i32_mul(l636, 4i32)), 0u32)?;
                        l637 = s_i32_0;
                        'blk_136: {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                            l638 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l637, 4u32)?;
                            'blk_137: {
                                if s_i32_0 != 0 {
                                    l639 = l638;
                                    s_i32_0 = ops::i32_load(vm, 0, l637, 12u32)?;
                                    l640 = s_i32_0;
                                    l641 = l0;
                                    l642 = l1;
                                    l643 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l637, 8u32)?;
                                    l644 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l641, l642, l643, l644, host)?;
                                    l645 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                    l646 = s_i32_0;
                                    ops::i32_store(vm, 0, l646, 0u32, l640)?;
                                    ops::i32_store(vm, 0, l646, 4u32, l645)?;
                                    l647 = l646;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l648 = s_i32_0;
                                    ops::i32_store(vm, 0, l648, 0u32, ops::i32_add(l648, 16i32))?;
                                    ops::i32_store(vm, 0, l648, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l648, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l648, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l648, 16u32, l647)?;
                                    l649 = l648;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l639, l649, host)?;
                                    l638 = s_i32_0;
                                } else {
                                }
                            }
                            l650 = l0;
                            l651 = l1;
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            l652 = s_i32_0;
                            l653 = l638;
                            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                            l654 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                            l655 = s_i32_0;
                            ops::i32_store(vm, 0, l655, 0u32, l652)?;
                            ops::i32_store(vm, 0, l655, 4u32, l653)?;
                            ops::i32_store(vm, 0, l655, 8u32, l654)?;
                            l656 = l655;
                            s_i32_0 = ops::i32_load(vm, 0, l637, 16u32)?;
                            l657 = s_i32_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l650, l651, l656, l657, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l658 = s_i32_0;
                            l659 = l631;
                            l660 = l658;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l659, l660, host)?;
                            l631 = s_i32_0;
                        }
                        l636 = ops::i32_add(l636, 1i32);
                        continue 'blk_135;
                        break 'blk_135;
                    }
                }
                l661 = l5;
                l662 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l661, l662, host)?;
                'blk_138: {
                    if s_i32_0 != 0 {
                        l663 = l631;
                        l664 = l0;
                        l665 = l1;
                        l666 = l2;
                        l667 = l7;
                        l668 = 1i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l667, l668, host)?;
                        l669 = s_i32_0;
                        vm.enter_call()?;
                        let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l664, l665, l666, l669, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        l670 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l663, l670, host)?;
                        l631 = s_i32_0;
                    } else {
                    }
                }
                l671 = l631;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l671));
            } else {
            }
        }
        l672 = l4;
        l673 = 40i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l672, l673, host)?;
        'blk_139: {
            if s_i32_0 != 0 {
                l674 = l0;
                l675 = l1;
                l676 = l2;
                l677 = l7;
                l678 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l677, l678, host)?;
                l679 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_e17485966f96(vm, dispatch, g_map, c_map, l674, l675, l676, l679, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l680 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l680, 0u32)?;
                l681 = s_i32_0;
                l682 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l681, l682, host)?;
                'blk_140: {
                    if s_i32_0 != 0 {
                        l683 = 1i32;
                        let __t92 = l683;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t92);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l680, 0u32)?;
                l684 = s_i32_0;
                l685 = 19i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l684, l685, host)?;
                'blk_141: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l680, 0u32)?;
                        l686 = s_i32_0;
                        l687 = 20i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l686, l687, host)?;
                    }
                }
                'blk_142: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l680, 8u32)?;
                        l688 = s_i32_0;
                        l689 = 0i64;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l688, l689, host)?;
                        l690 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l690));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_e17485966f96(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e17485966f96_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e4ff2f79de87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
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
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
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
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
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
    let mut l182: i64 = 0i64;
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
    let mut l197: i64 = 0i64;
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
    let mut l210: i64 = 0i64;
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
    let mut l236: i64 = 0i64;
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
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i64 = 0i64;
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
    let mut l280: i64 = 0i64;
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
    let mut l310: i64 = 0i64;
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
    let mut l325: i64 = 0i64;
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
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l12 = l1;
    l13 = l2;
    l14 = l3;
    l15 = l11;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l12, l13, l14, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    l18 = l17;
    l19 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l20 = l0;
            l21 = l1;
            l22 = l2;
            l23 = l3;
            l24 = l4;
            l25 = l5;
            l26 = l6;
            l27 = l7;
            l28 = l8;
            l29 = l9;
            l30 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l20, l21, l22, l23, l24, l25, l26, l27, l28, l29, l30, host)?;
            return Ok(());
        } else {
        }
    }
    l31 = l10;
    l32 = 2532i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l31, l32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l33 = l10;
            l34 = 2543i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l33, l34, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l35 = l10;
                    l36 = 2585i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l35, l36, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l37 = l0;
            l38 = l10;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l37, l38, host)?;
            l39 = l0;
            l40 = l1;
            l41 = l2;
            l42 = l3;
            l43 = l4;
            l44 = l5;
            l45 = l6;
            l46 = l7;
            l47 = l8;
            l48 = l9;
            l49 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l39, l40, l41, l42, l43, l44, l45, l46, l47, l48, l49, host)?;
            return Ok(());
        } else {
        }
    }
    l50 = l10;
    l51 = 2524i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l50, l51, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l52 = l10;
            l53 = 2529i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l52, l53, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l54 = l10;
                    l55 = 2531i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l54, l55, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l56 = l17;
            l57 = 7i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l56, l57, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l58 = l0;
                    l59 = l10;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l58, l59, host)?;
                    l60 = l0;
                    l61 = l1;
                    l62 = l2;
                    l63 = l3;
                    l64 = l4;
                    l65 = l5;
                    l66 = l6;
                    l67 = l7;
                    l68 = l8;
                    l69 = l9;
                    l70 = l11;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l60, l61, l62, l63, l64, l65, l66, l67, l68, l69, l70, host)?;
                    return Ok(());
                } else {
                }
            }
            l71 = l17;
            l72 = 8i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l71, l72, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l73 = l10;
                    l74 = 2524i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l73, l74, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980730i64;
                        } else {
                            l75 = l10;
                            l76 = 2529i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l75, l76, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980733i64;
                                } else {
                                    l77 = l10;
                                    l78 = 2530i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l77, l78, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980734i64;
                                        } else {
                                            s_i64_0 = 8589980735i64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l79 = s_i64_0;
                    l80 = l0;
                    l81 = l6;
                    l82 = l4;
                    l83 = l5;
                    l84 = 1i32;
                    l85 = l79;
                    l86 = l1;
                    l87 = l2;
                    l88 = l3;
                    l89 = l7;
                    vm.deduct_1(host)?;
                    l90 = l8;
                    l91 = l9;
                    l92 = l11;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l80, l81, l82, l83, l84, l85, l86, l87, l88, l89, l90, l91, l92, host)?;
                    return Ok(());
                } else {
                }
            }
            l93 = l10;
            l94 = 2524i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l93, l94, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980779i64;
                } else {
                    l95 = l10;
                    l96 = 2529i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l95, l96, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980786i64;
                        } else {
                            l97 = l10;
                            l98 = 2530i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l97, l98, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980787i64;
                                } else {
                                    s_i64_0 = 8589980788i64;
                                }
                            }
                        }
                    }
                }
            }
            l99 = s_i64_0;
            l100 = l0;
            l101 = l6;
            l102 = l4;
            l103 = l5;
            l104 = 2i32;
            l105 = l99;
            l106 = l1;
            l107 = l2;
            l108 = l3;
            l109 = l7;
            vm.deduct_1(host)?;
            l110 = l8;
            l111 = l9;
            l112 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l100, l101, l102, l103, l104, l105, l106, l107, l108, l109, l110, l111, l112, host)?;
            return Ok(());
        } else {
        }
    }
    l113 = l10;
    l114 = 2559i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l113, l114, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l115 = l17;
            l116 = 4i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l115, l116, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l117 = l17;
                    l118 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l117, l118, host)?;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l119 = l9;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l119, host)?;
                    l120 = s_i32_0;
                    l121 = l0;
                    l122 = 2213i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l121, l122, host)?;
                    l123 = l0;
                    l124 = 2199i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l123, l124, host)?;
                    l125 = l0;
                    l126 = 316i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l125, l126, host)?;
                    l127 = l0;
                    l128 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l128, host)?;
                    l129 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l127, l129, host)?;
                    l130 = l0;
                    l131 = l120;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l130, l131, host)?;
                    l132 = l0;
                    l133 = l1;
                    l134 = l2;
                    l135 = l3;
                    l136 = l4;
                    l137 = l5;
                    l138 = l6;
                    l139 = l7;
                    l140 = l8;
                    l141 = l9;
                    l142 = l11;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l132, l133, l134, l135, l136, l137, l138, l139, l140, l141, l142, host)?;
                    l143 = l0;
                    l144 = 2448i32;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l143, l144, host)?;
                    l145 = l0;
                    l146 = 2535i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l145, l146, host)?;
                    l147 = l0;
                    l148 = l120;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l147, l148, host)?;
                    l149 = l0;
                    l150 = l17;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l149, l150, host)?;
                    l151 = l0;
                    l152 = l17;
                    l153 = 0i32;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 16usize, l151, l152, l153, host)?;
                    l154 = l0;
                    l155 = 2215i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l154, l155, host)?;
                    l156 = l0;
                    l157 = 3i64;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 17usize, l156, l157, host)?;
                    l158 = l0;
                    l159 = 1i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l158, l159, host)?;
                    l160 = l0;
                    l161 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l160, l161, host)?;
                    l162 = l0;
                    l163 = 2517i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l162, l163, host)?;
                    l164 = l0;
                    l165 = l120;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l164, l165, host)?;
                    l166 = l0;
                    l167 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l166, l167, host)?;
                    l168 = l0;
                    l169 = 203i32;
                    l170 = 0i64;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l168, l169, l170, host)?;
                    l171 = l0;
                    l172 = 2216i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l171, l172, host)?;
                    l173 = l0;
                    l174 = 2214i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l173, l174, host)?;
                    return Ok(());
                } else {
                }
            }
            l175 = l17;
            l176 = 8i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l175, l176, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l177 = l0;
                    l178 = l6;
                    l179 = l4;
                    l180 = l5;
                    l181 = 1i32;
                    l182 = 8589980716i64;
                    l183 = l1;
                    l184 = l2;
                    l185 = l3;
                    l186 = l7;
                    l187 = l8;
                    l188 = l9;
                    l189 = l11;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l177, l178, l179, l180, l181, l182, l183, l184, l185, l186, l187, l188, l189, host)?;
                    return Ok(());
                } else {
                }
            }
            l190 = l17;
            l191 = 10i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l190, l191, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    l192 = l0;
                    l193 = l6;
                    l194 = l4;
                    l195 = l5;
                    l196 = 3i32;
                    l197 = 8589982117i64;
                    l198 = l1;
                    l199 = l2;
                    l200 = l3;
                    l201 = l7;
                    l202 = l8;
                    l203 = l9;
                    vm.deduct_1(host)?;
                    l204 = l11;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l192, l193, l194, l195, l196, l197, l198, l199, l200, l201, l202, l203, l204, host)?;
                    return Ok(());
                } else {
                }
            }
            l205 = l0;
            l206 = l6;
            l207 = l4;
            l208 = l5;
            l209 = 4i32;
            l210 = 8589982169i64;
            l211 = l1;
            l212 = l2;
            l213 = l3;
            l214 = l7;
            l215 = l8;
            l216 = l9;
            vm.deduct_1(host)?;
            l217 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l205, l206, l207, l208, l209, l210, l211, l212, l213, l214, l215, l216, l217, host)?;
            return Ok(());
        } else {
        }
    }
    l218 = l10;
    l219 = 2566i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l218, l219, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l220 = l10;
            l221 = 2568i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l220, l221, host)?;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l222 = l0;
            l223 = 2547i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l222, l223, host)?;
            l224 = l0;
            l225 = l1;
            l226 = l2;
            l227 = l3;
            l228 = l4;
            l229 = l5;
            l230 = l6;
            l231 = l7;
            l232 = l8;
            l233 = l9;
            l234 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l224, l225, l226, l227, l228, l229, l230, l231, l232, l233, l234, host)?;
            l235 = l0;
            l236 = 0i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 17usize, l235, l236, host)?;
            return Ok(());
        } else {
        }
    }
    l237 = l10;
    l238 = 2567i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l237, l238, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l239 = l10;
            l240 = 2569i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l239, l240, host)?;
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l241 = l0;
            l242 = 2532i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l241, l242, host)?;
            l243 = l0;
            l244 = 2547i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l243, l244, host)?;
            l245 = l0;
            vm.deduct_1(host)?;
            l246 = l1;
            l247 = l2;
            l248 = l3;
            l249 = l4;
            l250 = l5;
            l251 = l6;
            l252 = l7;
            l253 = l8;
            l254 = l9;
            l255 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l245, l246, l247, l248, l249, l250, l251, l252, l253, l254, l255, host)?;
            l256 = l0;
            l257 = 0i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 17usize, l256, l257, host)?;
            return Ok(());
        } else {
        }
    }
    l258 = l10;
    l259 = 2572i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l258, l259, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            l260 = l0;
            l261 = l6;
            l262 = l4;
            l263 = l5;
            vm.deduct_1(host)?;
            l264 = 5i32;
            l265 = 8589982134i64;
            l266 = l1;
            l267 = l2;
            l268 = l3;
            l269 = l7;
            l270 = l8;
            l271 = l9;
            l272 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l260, l261, l262, l263, l264, l265, l266, l267, l268, l269, l270, l271, l272, host)?;
            return Ok(());
        } else {
        }
    }
    l273 = l10;
    l274 = 2610i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l273, l274, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l275 = l0;
            l276 = l6;
            l277 = l4;
            l278 = l5;
            l279 = 6i32;
            l280 = 8589984708i64;
            l281 = l1;
            l282 = l2;
            l283 = l3;
            l284 = l7;
            l285 = l8;
            l286 = l9;
            l287 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l275, l276, l277, l278, l279, l280, l281, l282, l283, l284, l285, l286, l287, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    l288 = l10;
    l289 = 2611i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l288, l289, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l290 = l0;
            l291 = l6;
            l292 = l4;
            l293 = l5;
            l294 = 6i32;
            l295 = 8589982142i64;
            l296 = l1;
            l297 = l2;
            l298 = l3;
            l299 = l7;
            l300 = l8;
            l301 = l9;
            l302 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l290, l291, l292, l293, l294, l295, l296, l297, l298, l299, l300, l301, l302, host)?;
            return Ok(());
        } else {
        }
    }
    l303 = l10;
    l304 = 2612i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l303, l304, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l305 = l0;
            l306 = l6;
            l307 = l4;
            l308 = l5;
            l309 = 5i32;
            l310 = 8589982135i64;
            l311 = l1;
            l312 = l2;
            l313 = l3;
            l314 = l7;
            l315 = l8;
            l316 = l9;
            l317 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l305, l306, l307, l308, l309, l310, l311, l312, l313, l314, l315, l316, l317, host)?;
            return Ok(());
        } else {
        }
    }
    l318 = l10;
    l319 = 2613i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l318, l319, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            l320 = l0;
            l321 = l6;
            l322 = l4;
            l323 = l5;
            l324 = 5i32;
            l325 = 8589982136i64;
            l326 = l1;
            l327 = l2;
            l328 = l3;
            l329 = l7;
            l330 = l8;
            l331 = l9;
            l332 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l320, l321, l322, l323, l324, l325, l326, l327, l328, l329, l330, l331, l332, host)?;
            return Ok(());
        } else {
        }
    }
    l333 = l10;
    l334 = 2616i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l333, l334, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            l335 = l0;
            l336 = l6;
            l337 = l4;
            l338 = l5;
            l339 = 5i32;
            l340 = 8589992731i64;
            l341 = l1;
            l342 = l2;
            l343 = l3;
            l344 = l7;
            l345 = l8;
            l346 = l9;
            l347 = l11;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l335, l336, l337, l338, l339, l340, l341, l342, l343, l344, l345, l346, l347, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_8ce24d35204b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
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
        let mut l73: i32 = 0i32;
        let mut l74: i32 = 0i32;
        let mut l75: i32 = 0i32;
        let mut l76: i32 = 0i32;
        let mut l77: i32 = 0i32;
        let mut l78: i32 = 0i32;
        let mut l79: i64 = 0i64;
        let mut l80: i32 = 0i32;
        let mut l81: i32 = 0i32;
        let mut l82: i32 = 0i32;
        let mut l83: i32 = 0i32;
        let mut l84: i64 = 0i64;
        let mut l85: i32 = 0i32;
        let mut l86: i64 = 0i64;
        let mut l87: i32 = 0i32;
        let mut l88: i32 = 0i32;
        let mut l89: i32 = 0i32;
        let mut l90: i32 = 0i32;
        let mut l91: i32 = 0i32;
        let mut l92: i32 = 0i32;
        let mut l93: i32 = 0i32;
        let mut l94: i64 = 0i64;
        let mut l95: i32 = 0i32;
        let mut l96: i32 = 0i32;
        let mut l97: i32 = 0i32;
        let mut l98: i32 = 0i32;
        let mut l99: i32 = 0i32;
        let mut l100: i32 = 0i32;
        let mut l101: i32 = 0i32;
        let mut l102: i32 = 0i32;
        let mut l103: i64 = 0i64;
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
        let mut l144: i32 = 0i32;
        let mut l145: i32 = 0i32;
        let mut l146: i32 = 0i32;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i32 = 0i32;
        let mut l150: i64 = 0i64;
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
        let mut l193: i64 = 0i64;
        let mut l194: i32 = 0i32;
        let mut l195: i32 = 0i32;
        let mut l196: i64 = 0i64;
        let mut l197: i64 = 0i64;
        let mut l198: i32 = 0i32;
        let mut l199: i32 = 0i32;
        let mut l200: i32 = 0i32;
        let mut l201: i32 = 0i32;
        let mut l202: i32 = 0i32;
        let mut l203: i32 = 0i32;
        let mut l204: i32 = 0i32;
        let mut l205: i32 = 0i32;
        let mut l206: i64 = 0i64;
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
        let mut l239: i32 = 0i32;
        let mut l240: i32 = 0i32;
        let mut l241: i32 = 0i32;
        let mut l242: i32 = 0i32;
        let mut l243: i32 = 0i32;
        let mut l244: i32 = 0i32;
        let mut l245: i64 = 0i64;
        let mut l246: i32 = 0i32;
        let mut l247: i32 = 0i32;
        let mut l248: i32 = 0i32;
        let mut l249: i32 = 0i32;
        let mut l250: i32 = 0i32;
        let mut l251: i32 = 0i32;
        let mut l252: i64 = 0i64;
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
        let mut l279: i64 = 0i64;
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
        let mut l316: i64 = 0i64;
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
        let mut l342: i64 = 0i64;
        let mut l343: i32 = 0i32;
        let mut l344: i32 = 0i32;
        let mut l345: i32 = 0i32;
        let mut l346: i32 = 0i32;
        let mut l347: i32 = 0i32;
        let mut l348: i32 = 0i32;
        let mut l349: i64 = 0i64;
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
        let mut l370: i32 = 0i32;
        let mut l371: i32 = 0i32;
        let mut l372: i32 = 0i32;
        let mut l373: i32 = 0i32;
        let mut l374: i32 = 0i32;
        let mut l375: i32 = 0i32;
        let mut l376: i32 = 0i32;
        let mut l377: i32 = 0i32;
        let mut l378: i32 = 0i32;
        let mut l379: i32 = 0i32;
        let mut l380: i32 = 0i32;
        let mut l381: i32 = 0i32;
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
        let mut l398: i32 = 0i32;
        let mut l399: i32 = 0i32;
        let mut l400: i32 = 0i32;
        let mut l401: i32 = 0i32;
        let mut l402: i32 = 0i32;
        let mut l403: i32 = 0i32;
        let mut l404: i32 = 0i32;
        let mut l405: i32 = 0i32;
        let mut l406: i32 = 0i32;
        let mut l407: i32 = 0i32;
        let mut l408: i32 = 0i32;
        let mut l409: i32 = 0i32;
        let mut l410: i64 = 0i64;
        let mut l411: i32 = 0i32;
        let mut l412: i32 = 0i32;
        let mut l413: i32 = 0i32;
        let mut l414: i32 = 0i32;
        let mut l415: i32 = 0i32;
        let mut l416: i32 = 0i32;
        let mut l417: i64 = 0i64;
        let mut l418: i32 = 0i32;
        let mut l419: i32 = 0i32;
        let mut l420: i32 = 0i32;
        let mut l421: i32 = 0i32;
        let mut l422: i32 = 0i32;
        let mut l423: i32 = 0i32;
        let mut l424: i32 = 0i32;
        let mut l425: i32 = 0i32;
        let mut l426: i64 = 0i64;
        let mut l427: i32 = 0i32;
        let mut l428: i32 = 0i32;
        let mut l429: i32 = 0i32;
        let mut l430: i32 = 0i32;
        let mut l431: i32 = 0i32;
        let mut l432: i32 = 0i32;
        let mut l433: i32 = 0i32;
        let mut l434: i32 = 0i32;
        let mut l435: i32 = 0i32;
        let mut l436: i32 = 0i32;
        let mut l437: i32 = 0i32;
        let mut l438: i32 = 0i32;
        let mut l439: i32 = 0i32;
        let mut l440: i32 = 0i32;
        let mut l441: i32 = 0i32;
        let mut l442: i32 = 0i32;
        let mut l443: i32 = 0i32;
        let mut l444: i32 = 0i32;
        let mut l445: i32 = 0i32;
        let mut l446: i32 = 0i32;
        let mut l447: i32 = 0i32;
        let mut l448: i32 = 0i32;
        let mut l449: i32 = 0i32;
        let mut l450: i32 = 0i32;
        let mut l451: i32 = 0i32;
        let mut l452: i32 = 0i32;
        let mut l453: i32 = 0i32;
        let mut l454: i32 = 0i32;
        let mut l455: i32 = 0i32;
        let mut l456: i64 = 0i64;
        let mut l457: i32 = 0i32;
        let mut l458: i32 = 0i32;
        let mut l459: i32 = 0i32;
        let mut l460: i32 = 0i32;
        let mut l461: i32 = 0i32;
        let mut l462: i32 = 0i32;
        let mut l463: i32 = 0i32;
        let mut l464: i64 = 0i64;
        let mut l465: i32 = 0i32;
        let mut l466: i32 = 0i32;
        let mut l467: i32 = 0i32;
        let mut l468: i32 = 0i32;
        let mut l469: i32 = 0i32;
        let mut l470: i32 = 0i32;
        let mut l471: i32 = 0i32;
        let mut l472: i32 = 0i32;
        let mut l473: i32 = 0i32;
        let mut l474: i32 = 0i32;
        let mut l475: i32 = 0i32;
        let mut l476: i32 = 0i32;
        let mut l477: i32 = 0i32;
        let mut l478: i32 = 0i32;
        let mut l479: i32 = 0i32;
        let mut l480: i32 = 0i32;
        let mut l481: i32 = 0i32;
        let mut l482: i64 = 0i64;
        let mut l483: i32 = 0i32;
        let mut l484: i32 = 0i32;
        let mut l485: i32 = 0i32;
        let mut l486: i32 = 0i32;
        let mut l487: i32 = 0i32;
        let mut l488: i32 = 0i32;
        let mut l489: i64 = 0i64;
        let mut l490: i32 = 0i32;
        let mut l491: i32 = 0i32;
        let mut l492: i32 = 0i32;
        let mut l493: i32 = 0i32;
        let mut l494: i32 = 0i32;
        let mut l495: i32 = 0i32;
        let mut l496: i32 = 0i32;
        let mut l497: i32 = 0i32;
        let mut l498: i32 = 0i32;
        let mut l499: i32 = 0i32;
        let mut l500: i32 = 0i32;
        let mut l501: i32 = 0i32;
        let mut l502: i32 = 0i32;
        let mut l503: i32 = 0i32;
        let mut l504: i32 = 0i32;
        let mut l505: i32 = 0i32;
        let mut l506: i32 = 0i32;
        let mut l507: i32 = 0i32;
        let mut l508: i32 = 0i32;
        let mut l509: i32 = 0i32;
        let mut l510: i32 = 0i32;
        let mut l511: i32 = 0i32;
        let mut l512: i32 = 0i32;
        let mut l513: i32 = 0i32;
        let mut l514: i32 = 0i32;
        let mut l515: i32 = 0i32;
        let mut l516: i32 = 0i32;
        let mut l517: i32 = 0i32;
        let mut l518: i32 = 0i32;
        let mut l519: i32 = 0i32;
        let mut l520: i32 = 0i32;
        let mut l521: i64 = 0i64;
        let mut l522: i32 = 0i32;
        let mut l523: i32 = 0i32;
        let mut l524: i32 = 0i32;
        let mut l525: i32 = 0i32;
        let mut l526: i32 = 0i32;
        let mut l527: i32 = 0i32;
        let mut l528: i32 = 0i32;
        let mut l529: i32 = 0i32;
        let mut l530: i64 = 0i64;
        let mut l531: i32 = 0i32;
        let mut l532: i32 = 0i32;
        let mut l533: i32 = 0i32;
        let mut l534: i32 = 0i32;
        let mut l535: i32 = 0i32;
        let mut l536: i32 = 0i32;
        let mut l537: i32 = 0i32;
        let mut l538: i32 = 0i32;
        let mut l539: i32 = 0i32;
        let mut l540: i32 = 0i32;
        let mut l541: i32 = 0i32;
        let mut l542: i32 = 0i32;
        let mut l543: i32 = 0i32;
        let mut l544: i32 = 0i32;
        let mut l545: i32 = 0i32;
        let mut l546: i64 = 0i64;
        let mut l547: i32 = 0i32;
        let mut l548: i32 = 0i32;
        let mut l549: i32 = 0i32;
        let mut l550: i32 = 0i32;
        let mut l551: i32 = 0i32;
        let mut l552: i32 = 0i32;
        let mut l553: i32 = 0i32;
        let mut l554: i32 = 0i32;
        let mut l555: i32 = 0i32;
        let mut l556: i32 = 0i32;
        let mut l557: i32 = 0i32;
        let mut l558: i32 = 0i32;
        let mut l559: i32 = 0i32;
        let mut l560: i32 = 0i32;
        let mut l561: i32 = 0i32;
        let mut l562: i32 = 0i32;
        let mut l563: i32 = 0i32;
        let mut l564: i32 = 0i32;
        let mut l565: i32 = 0i32;
        let mut l566: i32 = 0i32;
        let mut l567: i32 = 0i32;
        let mut l568: i32 = 0i32;
        let mut l569: i32 = 0i32;
        let mut l570: i32 = 0i32;
        let mut l571: i32 = 0i32;
        let mut l572: i64 = 0i64;
        let mut l573: i32 = 0i32;
        let mut l574: i32 = 0i32;
        let mut l575: i32 = 0i32;
        let mut l576: i32 = 0i32;
        let mut l577: i32 = 0i32;
        let mut l578: i32 = 0i32;
        let mut l579: i32 = 0i32;
        let mut l580: i32 = 0i32;
        let mut l581: i32 = 0i32;
        let mut l582: i32 = 0i32;
        let mut l583: i32 = 0i32;
        let mut l584: i64 = 0i64;
        let mut l585: i32 = 0i32;
        let mut l586: i32 = 0i32;
        let mut l587: i32 = 0i32;
        let mut l588: i32 = 0i32;
        let mut l589: i32 = 0i32;
        let mut l590: i32 = 0i32;
        let mut l591: i32 = 0i32;
        let mut l592: i32 = 0i32;
        let mut l593: i64 = 0i64;
        let mut l594: i32 = 0i32;
        let mut l595: i32 = 0i32;
        let mut l596: i32 = 0i32;
        let mut l597: i32 = 0i32;
        let mut l598: i32 = 0i32;
        let mut l599: i32 = 0i32;
        let mut l600: i32 = 0i32;
        let mut l601: i64 = 0i64;
        let mut l602: i32 = 0i32;
        let mut l603: i32 = 0i32;
        let mut l604: i32 = 0i32;
        let mut l605: i32 = 0i32;
        let mut l606: i32 = 0i32;
        let mut l607: i32 = 0i32;
        let mut l608: i32 = 0i32;
        let mut l609: i32 = 0i32;
        let mut l610: i64 = 0i64;
        let mut l611: i32 = 0i32;
        let mut l612: i32 = 0i32;
        let mut l613: i32 = 0i32;
        let mut l614: i32 = 0i32;
        let mut l615: i32 = 0i32;
        let mut l616: i32 = 0i32;
        let mut l617: i32 = 0i32;
        let mut l618: i32 = 0i32;
        let mut l619: i32 = 0i32;
        let mut l620: i32 = 0i32;
        let mut l621: i64 = 0i64;
        let mut l622: i32 = 0i32;
        let mut l623: i32 = 0i32;
        let mut l624: i32 = 0i32;
        let mut l625: i32 = 0i32;
        let mut l626: i32 = 0i32;
        let mut l627: i32 = 0i32;
        let mut l628: i64 = 0i64;
        let mut l629: i64 = 0i64;
        let mut l630: i32 = 0i32;
        let mut l631: i32 = 0i32;
        let mut l632: i32 = 0i32;
        let mut l633: i32 = 0i32;
        let mut l634: i32 = 0i32;
        let mut l635: i32 = 0i32;
        let mut l636: i32 = 0i32;
        let mut l637: i32 = 0i32;
        let mut l638: i32 = 0i32;
        let mut l639: i32 = 0i32;
        let mut l640: i32 = 0i32;
        let mut l641: i32 = 0i32;
        let mut l642: i32 = 0i32;
        let mut l643: i32 = 0i32;
        let mut l644: i32 = 0i32;
        let mut l645: i32 = 0i32;
        let mut l646: i32 = 0i32;
        let mut l647: i32 = 0i32;
        let mut l648: i32 = 0i32;
        let mut l649: i32 = 0i32;
        let mut l650: i32 = 0i32;
        let mut l651: i32 = 0i32;
        let mut l652: i32 = 0i32;
        let mut l653: i32 = 0i32;
        let mut l654: i32 = 0i32;
        let mut l655: i32 = 0i32;
        let mut l656: i32 = 0i32;
        let mut l657: i32 = 0i32;
        let mut l658: i32 = 0i32;
        let mut l659: i32 = 0i32;
        let mut l660: i32 = 0i32;
        let mut l661: i32 = 0i32;
        let mut l662: i32 = 0i32;
        let mut l663: i32 = 0i32;
        let mut l664: i32 = 0i32;
        let mut l665: i32 = 0i32;
        let mut l666: i32 = 0i32;
        let mut l667: i32 = 0i32;
        let mut l668: i32 = 0i32;
        let mut l669: i32 = 0i32;
        let mut l670: i64 = 0i64;
        let mut l671: i32 = 0i32;
        let mut l672: i32 = 0i32;
        let mut l673: i32 = 0i32;
        let mut l674: i32 = 0i32;
        let mut l675: i32 = 0i32;
        let mut l676: i32 = 0i32;
        let mut l677: i32 = 0i32;
        let mut l678: i32 = 0i32;
        let mut l679: i32 = 0i32;
        let mut l680: i64 = 0i64;
        let mut l681: i32 = 0i32;
        let mut l682: i32 = 0i32;
        let mut l683: i32 = 0i32;
        let mut l684: i32 = 0i32;
        let mut l685: i32 = 0i32;
        let mut l686: i32 = 0i32;
        let mut l687: i32 = 0i32;
        let mut l688: i32 = 0i32;
        let mut l689: i32 = 0i32;
        let mut l690: i32 = 0i32;
        let mut l691: i64 = 0i64;
        let mut l692: i32 = 0i32;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
        l6 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 28u32)?;
        l7 = s_i32_0;
        l8 = l4;
        l9 = 0i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                l10 = 2i32;
                let __t0 = l10;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
            } else {
            }
        }
        l11 = l4;
        l12 = 1i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
        'blk_2: {
            if s_i32_0 != 0 {
                l13 = l5;
                l14 = 65535i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
                l15 = s_i32_0;
                let __t1 = l15;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
            } else {
            }
        }
        l16 = l4;
        l17 = 2i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
        'blk_3: {
            if s_i32_0 != 0 {
                l18 = 16i32;
                l19 = 3i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l19, host)?;
                l20 = s_i32_0;
                let __t2 = l18;
                let __t3 = l20;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t2, __t3);
            } else {
            }
        }
        l21 = l4;
        l22 = 3i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
        'blk_4: {
            if s_i32_0 != 0 {
                l23 = 14i32;
                let __t4 = l23;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
            } else {
            }
        }
        l24 = l4;
        l25 = 4i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l24, l25, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                l26 = 12i32;
                let __t5 = l26;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
            } else {
            }
        }
        l27 = l4;
        l28 = 5i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l27, l28, host)?;
        'blk_6: {
            if s_i32_0 != 0 {
                l29 = 15i32;
                let __t6 = l29;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
            } else {
            }
        }
        l30 = l4;
        l31 = 6i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l31, host)?;
        'blk_7: {
            if s_i32_0 != 0 {
                l32 = 16i32;
                l33 = l0;
                l34 = l1;
                l35 = 1i32;
                l36 = l6;
                l37 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
                l38 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l33, l34, l35, l38, host)?;
                l39 = s_i32_0;
                let __t7 = l32;
                let __t8 = l39;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t7, __t8);
            } else {
            }
        }
        l40 = l4;
        l41 = 7i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l40, l41, host)?;
        'blk_8: {
            if s_i32_0 != 0 {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l7, host)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                l42 = s_i32_0;
                l43 = 0i32;
                l44 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
                l45 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                l46 = s_i32_0;
                l47 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l47, l46) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
                        l48 = s_i32_0;
                        'blk_11: {
                            l49 = l0;
                            l50 = l1;
                            l51 = l2;
                            l52 = l48;
                            vm.enter_call()?;
                            let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l49, l50, l51, l52, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l53 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                            l54 = s_i32_0;
                            l55 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l54, l55, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l43 = 1i32;
                                } else {
                                }
                            }
                            l56 = l42;
                            l57 = l53;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l56, l57, host)?;
                        }
                        l47 = ops::i32_add(l47, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                'blk_13: {
                    if l43 != 0 {
                        l58 = 1i32;
                        let __t9 = l58;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t9);
                    } else {
                        l59 = 18i32;
                        l60 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l42, host)?;
                        l61 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                        l62 = s_i32_0;
                        ops::i32_store8(vm, 0, l62, 0u32, l59)?;
                        ops::i32_store(vm, 0, l62, 4u32, l60)?;
                        ops::i32_store(vm, 0, l62, 8u32, l61)?;
                        l63 = l62;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l64 = l4;
        l65 = 8i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l64, l65, host)?;
        'blk_14: {
            if s_i32_0 != 0 {
                l66 = l0;
                l67 = l1;
                l68 = l2;
                l69 = l7;
                l70 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l69, l70, host)?;
                l71 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l66, l67, l68, l71, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l72 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l73 = s_i32_0;
                l74 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l73, l74, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        l75 = 1i32;
                        let __t10 = l75;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t10);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l76 = s_i32_0;
                l77 = 18i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l76, l77, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                        l78 = s_i32_0;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l5, host)?;
                        l79 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l78, l79, host)?;
                        l80 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
                l81 = s_i32_0;
                l82 = 21i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l81, l82, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
                        l83 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                        l84 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l83, l84, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        l85 = s_i32_0;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, l5, host)?;
                        l86 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l85, l86, host)?;
                        l87 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l87));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l88 = l4;
        vm.deduct_1(host)?;
        l89 = 9i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l88, l89, host)?;
        'blk_18: {
            if s_i32_0 != 0 {
                l90 = l0;
                l91 = l1;
                l92 = l2;
                l93 = l7;
                l94 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l93, l94, host)?;
                l95 = s_i32_0;
                let __t11 = l90;
                let __t12 = l91;
                let __t13 = l92;
                let __t14 = l95;
                l0 = __t11;
                l1 = __t12;
                l2 = __t13;
                l3 = __t14;
                continue 'self_tail;
            } else {
            }
        }
        l96 = l4;
        l97 = 10i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l96, l97, host)?;
        'blk_19: {
            if s_i32_0 != 0 {
                l98 = 17i32;
                l99 = l0;
                l100 = l1;
                l101 = 1i32;
                l102 = l6;
                l103 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l102, l103, host)?;
                l104 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l99, l100, l101, l104, host)?;
                l105 = s_i32_0;
                let __t15 = l98;
                let __t16 = l105;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t15, __t16);
            } else {
            }
        }
        l106 = l4;
        l107 = 11i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l106, l107, host)?;
        'blk_20: {
            if s_i32_0 != 0 {
                l108 = l0;
                l109 = l1;
                l110 = l2;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l111 = s_i32_0;
                let __t17 = l108;
                let __t18 = l109;
                let __t19 = l110;
                let __t20 = l111;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 14usize, __t17, __t18, __t19, __t20);
            } else {
            }
        }
        l112 = l4;
        l113 = 12i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l112, l113, host)?;
        'blk_21: {
            if s_i32_0 != 0 {
                l114 = l4;
                l115 = 15i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l114, l115, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_22: {
            if s_i32_0 != 0 {
                l116 = 0i32;
                let __t21 = l116;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t21);
            } else {
            }
        }
        l117 = l4;
        l118 = 16i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l117, l118, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l7, host)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                l119 = s_i32_0;
                l120 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                l121 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                l122 = s_i32_0;
                l123 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l123, l122) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l121, ops::i32_mul(l123, 4i32)), 0u32)?;
                        l124 = s_i32_0;
                        'blk_26: {
                            l125 = l119;
                            l126 = l0;
                            l127 = l1;
                            l128 = l2;
                            l129 = l124;
                            vm.enter_call()?;
                            let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l126, l127, l128, l129, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l130 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l125, l130, host)?;
                        }
                        l123 = ops::i32_add(l123, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
                l131 = l0;
                l132 = l1;
                l133 = l2;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l134 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l119, host)?;
                l135 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 17usize, l131, l132, l133, l134, l135, host)?;
                l136 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l136, 8u32)?;
                l137 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l137));
            } else {
            }
        }
        l138 = l4;
        l139 = 17i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l138, l139, host)?;
        'blk_27: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                l140 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l141 = s_i32_0;
                l142 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
                l143 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
                l144 = s_i32_0;
                l145 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l145, l144) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
                        l146 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                            l147 = s_i32_0;
                            l148 = 15i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l147, l148, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l146, 40u32)?;
                                    l149 = s_i32_0;
                                    l150 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l149, l150, host)?;
                                    l151 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 16u32)?;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, s_i64_0, host)?;
                                    l152 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 16u32)?;
                                    l153 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l153, 0u32)?;
                                    l154 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
                                    l155 = s_i32_0;
                                    l156 = 0i32;
                                    'blk_32: {
                                        'blk_33: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l156, l155) != 0 {
                                                break 'blk_32;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l154, ops::i32_mul(l156, 4i32)), 0u32)?;
                                            l157 = s_i32_0;
                                            'blk_34: {
                                                l158 = l152;
                                                l159 = l0;
                                                l160 = l1;
                                                l161 = 1i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l157, 0u32)?;
                                                l162 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l159, l160, l161, l162, host)?;
                                                l163 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l158, l163, host)?;
                                            }
                                            l156 = ops::i32_add(l156, 1i32);
                                            continue 'blk_33;
                                            break 'blk_33;
                                        }
                                    }
                                    l164 = l141;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 12u32)?;
                                    l165 = s_i32_0;
                                    l166 = l0;
                                    l167 = l1;
                                    l168 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                                    l169 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l166, l167, l168, l169, host)?;
                                    l170 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l152, host)?;
                                    l171 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                    l172 = s_i32_0;
                                    ops::i32_store(vm, 0, l172, 0u32, l165)?;
                                    ops::i32_store(vm, 0, l172, 4u32, l170)?;
                                    ops::i32_store(vm, 0, l172, 8u32, l171)?;
                                    l173 = l172;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l174 = s_i32_0;
                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                    ops::i32_store(vm, 0, l174, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l174, 16u32, l173)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l164, l175, host)?;
                                    l141 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l145 = ops::i32_add(l145, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
                l177 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l177, host)?;
                l176 = s_i32_0;
                l178 = 0i32;
                l179 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l179, 0u32)?;
                l180 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l179, 4u32)?;
                l181 = s_i32_0;
                l182 = 0i32;
                'blk_35: {
                    'blk_36: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l182, l181) != 0 {
                            break 'blk_35;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l180, ops::i32_mul(l182, 4i32)), 0u32)?;
                        l183 = s_i32_0;
                        'blk_37: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l183, 0u32)?;
                            l184 = s_i32_0;
                            l185 = l184;
                            l186 = 12i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l185, l186, host)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l187 = l184;
                                    l188 = 13i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l187, l188, host)?;
                                }
                            }
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    l189 = l0;
                                    l190 = l1;
                                    l191 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 24u32)?;
                                    l192 = s_i32_0;
                                    l193 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l192, l193, host)?;
                                    l194 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l189, l190, l191, l194, host)?;
                                    l195 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 28u32)?;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                                    l196 = s_i64_0;
                                    l197 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l196, l197, host)?;
                                    'blk_40: {
                                        if s_i32_0 != 0 {
                                            l198 = l0;
                                            l199 = l1;
                                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            l200 = s_i32_0;
                                            l201 = l140;
                                            l202 = l141;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                            l203 = s_i32_0;
                                            ops::i32_store(vm, 0, l203, 0u32, l200)?;
                                            ops::i32_store(vm, 0, l203, 4u32, l201)?;
                                            ops::i32_store(vm, 0, l203, 8u32, l202)?;
                                            l204 = l203;
                                            s_i32_0 = ops::i32_load(vm, 0, l183, 28u32)?;
                                            l205 = s_i32_0;
                                            l206 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l205, l206, host)?;
                                            l207 = s_i32_0;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l198, l199, l204, l207, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l208 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l208, 0u32)?;
                                            l209 = s_i32_0;
                                            l210 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l209, l210, host)?;
                                            'blk_41: {
                                                if s_i32_0 != 0 {
                                                    l178 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    l211 = l140;
                                    s_i32_0 = ops::i32_load(vm, 0, l183, 12u32)?;
                                    l212 = s_i32_0;
                                    l213 = l195;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                    l214 = s_i32_0;
                                    ops::i32_store(vm, 0, l214, 0u32, l212)?;
                                    ops::i32_store(vm, 0, l214, 4u32, l213)?;
                                    l215 = l214;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l216 = s_i32_0;
                                    ops::i32_store(vm, 0, l216, 0u32, ops::i32_add(l216, 16i32))?;
                                    ops::i32_store(vm, 0, l216, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l216, 16u32, l215)?;
                                    l217 = l216;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l211, l217, host)?;
                                    l140 = s_i32_0;
                                    l218 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l218, host)?;
                                    l176 = s_i32_0;
                                } else {
                                    l219 = l0;
                                    l220 = l1;
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    l221 = s_i32_0;
                                    l222 = l140;
                                    l223 = l141;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                    l224 = s_i32_0;
                                    ops::i32_store(vm, 0, l224, 0u32, l221)?;
                                    ops::i32_store(vm, 0, l224, 4u32, l222)?;
                                    ops::i32_store(vm, 0, l224, 8u32, l223)?;
                                    l225 = l224;
                                    l226 = l183;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l219, l220, l225, l226, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l227 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l227, 0u32)?;
                                    l228 = s_i32_0;
                                    l229 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l228, l229, host)?;
                                    'blk_42: {
                                        if s_i32_0 != 0 {
                                            l178 = 1i32;
                                        } else {
                                        }
                                    }
                                    l176 = l227;
                                }
                            }
                        }
                        l182 = ops::i32_add(l182, 1i32);
                        continue 'blk_36;
                        break 'blk_36;
                    }
                }
                'blk_43: {
                    if l178 != 0 {
                        l230 = 1i32;
                        let __t22 = l230;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t22);
                    } else {
                        l231 = l176;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l231));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l232 = l4;
        l233 = 18i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l232, l233, host)?;
        'blk_44: {
            if s_i32_0 != 0 {
                l234 = l0;
                l235 = l1;
                l236 = l2;
                l237 = l7;
                l238 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l237, l238, host)?;
                l239 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l234, l235, l236, l239, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l240 = s_i32_0;
                l241 = l0;
                l242 = l1;
                l243 = l2;
                l244 = l7;
                l245 = 1i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l244, l245, host)?;
                l246 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l241, l242, l243, l246, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l247 = s_i32_0;
                l248 = l0;
                l249 = l1;
                l250 = l2;
                l251 = l7;
                l252 = 2i64;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l251, l252, host)?;
                l253 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l248, l249, l250, l253, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l254 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l240, 0u32)?;
                l255 = s_i32_0;
                l256 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l255, l256, host)?;
                'blk_45: {
                    if s_i32_0 != 0 {
                        l257 = 1i32;
                        let __t23 = l257;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t23);
                    } else {
                    }
                }
                l258 = l247;
                l259 = l254;
                let __t24 = l258;
                let __t25 = l259;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 20usize, __t24, __t25);
            } else {
            }
        }
        l260 = l4;
        l261 = 19i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l260, l261, host)?;
        'blk_46: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l262 = l4;
                l263 = 20i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l262, l263, host)?;
            }
        }
        'blk_47: {
            if s_i32_0 != 0 {
                l264 = 0i32;
                let __t26 = l264;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t26);
            } else {
            }
        }
        l265 = l4;
        l266 = 21i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l265, l266, host)?;
        'blk_48: {
            if s_i32_0 != 0 {
                l267 = l4;
                l268 = 23i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l267, l268, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_49: {
            if s_i32_0 != 0 {
                l269 = 1i32;
                let __t27 = l269;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t27);
            } else {
            }
        }
        l270 = l4;
        l271 = 24i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l270, l271, host)?;
        'blk_50: {
            if s_i32_0 != 0 {
                l272 = 0i32;
                let __t28 = l272;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t28);
            } else {
            }
        }
        vm.deduct_1(host)?;
        l273 = l4;
        l274 = 25i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l273, l274, host)?;
        'blk_51: {
            if s_i32_0 != 0 {
                l275 = l0;
                l276 = l1;
                l277 = l2;
                l278 = l7;
                l279 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l278, l279, host)?;
                l280 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l275, l276, l277, l280, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l281 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
                l282 = s_i32_0;
                l283 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l282, l283, host)?;
                'blk_52: {
                    if s_i32_0 != 0 {
                        l284 = 1i32;
                        let __t29 = l284;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t29);
                    } else {
                    }
                }
                l285 = l5;
                l286 = 2524i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l285, l286, host)?;
                'blk_53: {
                    if s_i32_0 != 0 {
                        l287 = l281;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l287));
                    } else {
                    }
                }
                l288 = l5;
                l289 = 2529i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l288, l289, host)?;
                'blk_54: {
                    if s_i32_0 != 0 {
                        l290 = l5;
                        l291 = 2531i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l290, l291, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_55: {
                    if s_i32_0 != 0 {
                        l292 = 5i32;
                        let __t30 = l292;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t30);
                    } else {
                    }
                }
                l293 = l5;
                l294 = 2532i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l293, l294, host)?;
                'blk_56: {
                    if s_i32_0 != 0 {
                        l295 = 2i32;
                        let __t31 = l295;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t31);
                    } else {
                    }
                }
                l296 = l5;
                l297 = 2543i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l296, l297, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l298 = l5;
                        l299 = 2572i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l298, l299, host)?;
                    }
                }
                'blk_58: {
                    if s_i32_0 != 0 {
                        l300 = 7i32;
                        let __t32 = l300;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t32);
                    } else {
                    }
                }
                l301 = l5;
                l302 = 2559i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l301, l302, host)?;
                'blk_59: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
                        l303 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, l303, host)?;
                        'blk_60: {
                            if s_i32_0 != 0 {
                                l304 = 20i32;
                                l305 = l281;
                                let __t33 = l304;
                                let __t34 = l305;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t33, __t34);
                            } else {
                                s_i32_0 = l281;
                            }
                        }
                        l306 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l306));
                    } else {
                    }
                }
                l307 = l5;
                l308 = 2566i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l307, l308, host)?;
                'blk_61: {
                    if s_i32_0 != 0 {
                        l309 = l5;
                        l310 = 2569i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l309, l310, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_62: {
                    if s_i32_0 != 0 {
                        l311 = 2i32;
                        let __t35 = l311;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t35);
                    } else {
                    }
                }
                l312 = l5;
                l313 = 2585i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l312, l313, host)?;
                'blk_63: {
                    if s_i32_0 != 0 {
                        l314 = 16i32;
                        s_i32_0 = ops::i32_load(vm, 0, l281, 8u32)?;
                        l315 = s_i32_0;
                        l316 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l315, l316, host)?;
                        l317 = s_i32_0;
                        let __t36 = l314;
                        let __t37 = l317;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t36, __t37);
                    } else {
                    }
                }
                l318 = l5;
                l319 = 2610i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l318, l319, host)?;
                'blk_64: {
                    if s_i32_0 != 0 {
                        l320 = 12i32;
                        let __t38 = l320;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t38);
                    } else {
                    }
                }
                l321 = l5;
                l322 = 2611i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l321, l322, host)?;
                'blk_65: {
                    if s_i32_0 != 0 {
                        l323 = 9i32;
                        let __t39 = l323;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t39);
                    } else {
                    }
                }
                l324 = l5;
                l325 = 2612i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l324, l325, host)?;
                'blk_66: {
                    if s_i32_0 != 0 {
                        l326 = 20i32;
                        l327 = 13i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l327, host)?;
                        l328 = s_i32_0;
                        let __t40 = l326;
                        let __t41 = l328;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t40, __t41);
                    } else {
                    }
                }
                l329 = l5;
                l330 = 2613i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l329, l330, host)?;
                'blk_67: {
                    if s_i32_0 != 0 {
                        l331 = 14i32;
                        let __t42 = l331;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t42);
                    } else {
                    }
                }
                l332 = l5;
                l333 = 2616i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l332, l333, host)?;
                'blk_68: {
                    if s_i32_0 != 0 {
                        l334 = 20i32;
                        l335 = l281;
                        let __t43 = l334;
                        let __t44 = l335;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t43, __t44);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l336 = l4;
        l337 = 26i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l336, l337, host)?;
        'blk_69: {
            if s_i32_0 != 0 {
                l338 = l0;
                l339 = l1;
                l340 = l2;
                vm.deduct_1(host)?;
                l341 = l7;
                l342 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l341, l342, host)?;
                l343 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l338, l339, l340, l343, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l344 = s_i32_0;
                l345 = l0;
                l346 = l1;
                l347 = l2;
                l348 = l7;
                l349 = 1i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l348, l349, host)?;
                l350 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l345, l346, l347, l350, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l351 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                l352 = s_i32_0;
                l353 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l352, l353, host)?;
                'blk_70: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                        l354 = s_i32_0;
                        l355 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l354, l355, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_71: {
                    if s_i32_0 != 0 {
                        l356 = 1i32;
                        let __t45 = l356;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t45);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                l357 = s_i32_0;
                l358 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l357, l358, host)?;
                'blk_72: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l351;
                    } else {
                        s_i32_0 = l344;
                    }
                }
                l359 = s_i32_0;
                l360 = l5;
                l361 = 2518i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l360, l361, host)?;
                'blk_73: {
                    if s_i32_0 != 0 {
                        l362 = l5;
                        l363 = 2523i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l362, l363, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_74: {
                    if s_i32_0 != 0 {
                        l364 = l359;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l364));
                    } else {
                    }
                }
                l365 = l5;
                l366 = 2527i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l365, l366, host)?;
                'blk_75: {
                    if s_i32_0 != 0 {
                        l367 = l5;
                        l368 = 2528i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l367, l368, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_76: {
                    if s_i32_0 != 0 {
                        l369 = l344;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l369));
                    } else {
                    }
                }
                l370 = l5;
                l371 = 2533i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l370, l371, host)?;
                'blk_77: {
                    if s_i32_0 != 0 {
                        l372 = l5;
                        l373 = 2540i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l372, l373, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_78: {
                    if s_i32_0 != 0 {
                        l374 = 2i32;
                        let __t46 = l374;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t46);
                    } else {
                    }
                }
                l375 = l5;
                l376 = 2546i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l375, l376, host)?;
                'blk_79: {
                    if s_i32_0 != 0 {
                        l377 = l359;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l377));
                    } else {
                    }
                }
                l378 = l5;
                l379 = 2553i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l378, l379, host)?;
                'blk_80: {
                    if s_i32_0 != 0 {
                        l380 = l5;
                        l381 = 2555i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l380, l381, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_81: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l359, 0u32)?;
                        l382 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l382, host)?;
                        'blk_82: {
                            if s_i32_0 != 0 {
                                l383 = 20i32;
                                l384 = l359;
                                let __t47 = l383;
                                let __t48 = l384;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t47, __t48);
                            } else {
                                s_i32_0 = l359;
                            }
                        }
                        l385 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l385));
                    } else {
                    }
                }
                l386 = l5;
                l387 = 2556i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l386, l387, host)?;
                'blk_83: {
                    if s_i32_0 != 0 {
                        l388 = l5;
                        l389 = 2558i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l388, l389, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_84: {
                    if s_i32_0 != 0 {
                        l390 = 20i32;
                        l391 = l359;
                        let __t49 = l390;
                        let __t50 = l391;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t49, __t50);
                    } else {
                    }
                }
                l392 = l5;
                l393 = 2560i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l392, l393, host)?;
                'blk_85: {
                    if s_i32_0 != 0 {
                        l394 = l5;
                        l395 = 2561i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l394, l395, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_86: {
                    if s_i32_0 != 0 {
                        l396 = 20i32;
                        l397 = l344;
                        let __t51 = l396;
                        let __t52 = l397;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t51, __t52);
                    } else {
                    }
                }
                l398 = l5;
                l399 = 2563i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l398, l399, host)?;
                'blk_87: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l400 = s_i32_0;
                        l401 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l400, l401, host)?;
                        'blk_88: {
                            if s_i32_0 != 0 {
                                l402 = 1i32;
                                let __t53 = l402;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t53);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l403 = s_i32_0;
                        l404 = 13i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l403, l404, host)?;
                        'blk_89: {
                            if s_i32_0 != 0 {
                                l405 = 19i32;
                                l406 = 12i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l406, host)?;
                                l407 = s_i32_0;
                                let __t54 = l405;
                                let __t55 = l407;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t54, __t55);
                            } else {
                            }
                        }
                        vm.deduct_1(host)?;
                        l408 = 19i32;
                        s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                        l409 = s_i32_0;
                        l410 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l409, l410, host)?;
                        l411 = s_i32_0;
                        let __t56 = l408;
                        let __t57 = l411;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t56, __t57);
                    } else {
                    }
                }
                l412 = l5;
                l413 = 2570i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l412, l413, host)?;
                'blk_90: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l414 = s_i32_0;
                        l415 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l414, l415, host)?;
                        'blk_91: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l351;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                                l416 = s_i32_0;
                                l417 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l416, l417, host)?;
                            }
                        }
                        l418 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l418));
                    } else {
                    }
                }
                l419 = l5;
                l420 = 2571i32;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l419, l420, host)?;
                'blk_92: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l421 = s_i32_0;
                        l422 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l421, l422, host)?;
                        'blk_93: {
                            if s_i32_0 != 0 {
                                l423 = 1i32;
                                let __t58 = l423;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t58);
                            } else {
                                l424 = 20i32;
                                s_i32_0 = ops::i32_load(vm, 0, l344, 8u32)?;
                                l425 = s_i32_0;
                                l426 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l425, l426, host)?;
                                l427 = s_i32_0;
                                let __t59 = l424;
                                let __t60 = l427;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t59, __t60);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l428 = l5;
                l429 = 2581i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l428, l429, host)?;
                'blk_94: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l430 = s_i32_0;
                        l431 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l430, l431, host)?;
                        'blk_95: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                                l432 = s_i32_0;
                                l433 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l432, l433, host)?;
                            }
                        }
                        'blk_96: {
                            if s_i32_0 != 0 {
                                l434 = 1i32;
                                let __t61 = l434;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t61);
                            } else {
                                l435 = 17i32;
                                l436 = l344;
                                let __t62 = l435;
                                let __t63 = l436;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t62, __t63);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l437 = l5;
                l438 = 2582i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l437, l438, host)?;
                'blk_97: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l439 = l5;
                        l440 = 2583i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l439, l440, host)?;
                    }
                }
                'blk_98: {
                    if s_i32_0 != 0 {
                        l441 = 0i32;
                        let __t64 = l441;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t64);
                    } else {
                    }
                }
                l442 = l5;
                l443 = 2609i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l442, l443, host)?;
                'blk_99: {
                    if s_i32_0 != 0 {
                        l444 = 20i32;
                        l445 = 11i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l445, host)?;
                        l446 = s_i32_0;
                        let __t65 = l444;
                        let __t66 = l446;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t65, __t66);
                    } else {
                    }
                }
                l447 = l5;
                l448 = 2614i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l447, l448, host)?;
                'blk_100: {
                    if s_i32_0 != 0 {
                        l449 = 16i32;
                        l450 = l359;
                        let __t67 = l449;
                        let __t68 = l450;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t67, __t68);
                    } else {
                    }
                }
                l451 = l5;
                l452 = 2615i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l451, l452, host)?;
                'blk_101: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l344, 0u32)?;
                        l453 = s_i32_0;
                        l454 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l453, l454, host)?;
                        'blk_102: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l351, 8u32)?;
                                l455 = s_i32_0;
                                l456 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l455, l456, host)?;
                            } else {
                                s_i32_0 = l344;
                            }
                        }
                        l457 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l457));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l458 = l4;
        l459 = 27i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l458, l459, host)?;
        vm.deduct_1(host)?;
        'blk_103: {
            if s_i32_0 != 0 {
                l460 = l0;
                l461 = l1;
                l462 = l2;
                l463 = l7;
                l464 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l463, l464, host)?;
                l465 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l460, l461, l462, l465, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l466 = s_i32_0;
                l467 = l5;
                l468 = 2564i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l467, l468, host)?;
                'blk_104: {
                    if s_i32_0 != 0 {
                        l469 = 19i32;
                        l470 = l466;
                        let __t69 = l469;
                        let __t70 = l470;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t69, __t70);
                    } else {
                    }
                }
                l471 = l5;
                l472 = 2565i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l471, l472, host)?;
                'blk_105: {
                    if s_i32_0 != 0 {
                        l473 = 20i32;
                        l474 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l474, host)?;
                        l475 = s_i32_0;
                        let __t71 = l473;
                        let __t72 = l475;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t71, __t72);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l476 = l4;
        l477 = 28i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l476, l477, host)?;
        'blk_106: {
            if s_i32_0 != 0 {
                l478 = l0;
                l479 = l1;
                l480 = l2;
                l481 = l7;
                l482 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l481, l482, host)?;
                l483 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l478, l479, l480, l483, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l484 = s_i32_0;
                l485 = l0;
                l486 = l1;
                l487 = 1i32;
                l488 = l6;
                l489 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l488, l489, host)?;
                l490 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l485, l486, l487, l490, host)?;
                l491 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l484, 0u32)?;
                l492 = s_i32_0;
                l493 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l492, l493, host)?;
                'blk_107: {
                    if s_i32_0 != 0 {
                        l494 = 1i32;
                        let __t73 = l494;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t73);
                    } else {
                    }
                }
                l495 = l484;
                l496 = l491;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l495, l496, host)?;
                'blk_108: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l491;
                    } else {
                        l497 = 20i32;
                        l498 = l491;
                        let __t74 = l497;
                        let __t75 = l498;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t74, __t75);
                    }
                }
                l499 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l499));
            } else {
            }
        }
        l500 = l4;
        l501 = 29i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l500, l501, host)?;
        'blk_109: {
            if s_i32_0 != 0 {
                l502 = l0;
                l503 = l1;
                l504 = 1i32;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l505 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l502, l503, l504, l505, host)?;
                l506 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l506, 0u32)?;
                l507 = s_i32_0;
                l508 = 22i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l507, l508, host)?;
                'blk_110: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l509 = 22i32;
                s_i32_0 = ops::i32_load(vm, 0, l506, 4u32)?;
                l510 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                l511 = s_i32_0;
                ops::i32_store(vm, 0, l511, 0u32, ops::i32_add(l511, 16i32))?;
                ops::i32_store(vm, 0, l511, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l511, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l511, 12u32, 1i32)?;
                l512 = l511;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                l513 = s_i32_0;
                ops::i32_store8(vm, 0, l513, 0u32, l509)?;
                ops::i32_store(vm, 0, l513, 4u32, l510)?;
                ops::i32_store(vm, 0, l513, 8u32, l512)?;
                l514 = l513;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l514));
            } else {
            }
        }
        l515 = l4;
        l516 = 30i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l515, l516, host)?;
        'blk_111: {
            if s_i32_0 != 0 {
                l517 = l0;
                l518 = l1;
                l519 = l2;
                l520 = l7;
                l521 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l520, l521, host)?;
                l522 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l517, l518, l519, l522, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l523 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l523, 0u32)?;
                l524 = s_i32_0;
                l525 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l524, l525, host)?;
                'blk_112: {
                    if s_i32_0 != 0 {
                        l526 = 1i32;
                        let __t76 = l526;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t76);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l523, 0u32)?;
                l527 = s_i32_0;
                l528 = 22i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l527, l528, host)?;
                vm.deduct_1(host)?;
                'blk_113: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                l529 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l523, 4u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                l530 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l529, l530, host)?;
                l531 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l531, 16u32)?;
                l532 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l532, 0u32)?;
                l533 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l532, 4u32)?;
                l534 = s_i32_0;
                l535 = 0i32;
                'blk_114: {
                    'blk_115: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l535, l534) != 0 {
                            break 'blk_114;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l533, ops::i32_mul(l535, 4i32)), 0u32)?;
                        l536 = s_i32_0;
                        'blk_116: {
                            s_i32_0 = ops::i32_load(vm, 0, l536, 0u32)?;
                            l537 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
                            l538 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l537, l538, host)?;
                            'blk_117: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l536, 4u32)?;
                                    l539 = s_i32_0;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l539));
                                } else {
                                }
                            }
                        }
                        l535 = ops::i32_add(l535, 1i32);
                        continue 'blk_115;
                        break 'blk_115;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l540 = l4;
        l541 = 31i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l540, l541, host)?;
        'blk_118: {
            if s_i32_0 != 0 {
                l542 = l0;
                l543 = l1;
                l544 = l2;
                l545 = l7;
                l546 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l545, l546, host)?;
                l547 = s_i32_0;
                let __t77 = l542;
                let __t78 = l543;
                let __t79 = l544;
                let __t80 = l547;
                l0 = __t77;
                l1 = __t78;
                l2 = __t79;
                l3 = __t80;
                continue 'self_tail;
            } else {
            }
        }
        l548 = l4;
        l549 = 32i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l548, l549, host)?;
        'blk_119: {
            if s_i32_0 != 0 {
                l550 = l0;
                l551 = l1;
                l552 = 1i32;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load(vm, 0, l3, 20u32)?;
                l553 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l550, l551, l552, l553, host)?;
                l554 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l554, 0u32)?;
                l555 = s_i32_0;
                l556 = 24i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l555, l556, host)?;
                'blk_120: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l557 = 24i32;
                s_i32_0 = ops::i32_load(vm, 0, l554, 4u32)?;
                l558 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                l559 = s_i32_0;
                ops::i32_store(vm, 0, l559, 0u32, ops::i32_add(l559, 16i32))?;
                ops::i32_store(vm, 0, l559, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l559, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l559, 12u32, 1i32)?;
                l560 = l559;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                l561 = s_i32_0;
                ops::i32_store8(vm, 0, l561, 0u32, l557)?;
                ops::i32_store(vm, 0, l561, 4u32, l558)?;
                ops::i32_store(vm, 0, l561, 8u32, l560)?;
                l562 = l561;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l562));
            } else {
            }
        }
        l563 = l4;
        l564 = 33i32;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l563, l564, host)?;
        'blk_121: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l565 = l4;
                l566 = 34i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l565, l566, host)?;
            }
        }
        'blk_122: {
            if s_i32_0 != 0 {
                l567 = 19i32;
                l568 = l0;
                l569 = l1;
                l570 = 1i32;
                l571 = l6;
                l572 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l571, l572, host)?;
                l573 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l568, l569, l570, l573, host)?;
                l574 = s_i32_0;
                let __t81 = l567;
                let __t82 = l574;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t81, __t82);
            } else {
            }
        }
        l575 = l4;
        l576 = 35i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l575, l576, host)?;
        'blk_123: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l577 = l4;
                l578 = 36i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l577, l578, host)?;
            }
        }
        'blk_124: {
            if s_i32_0 != 0 {
                l579 = 20i32;
                l580 = l0;
                l581 = l1;
                l582 = 1i32;
                l583 = l6;
                l584 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l583, l584, host)?;
                l585 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l580, l581, l582, l585, host)?;
                l586 = s_i32_0;
                let __t83 = l579;
                let __t84 = l586;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t83, __t84);
            } else {
            }
        }
        l587 = l4;
        l588 = 37i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l587, l588, host)?;
        'blk_125: {
            if s_i32_0 != 0 {
                l589 = l0;
                l590 = l1;
                l591 = 1i32;
                l592 = l6;
                l593 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l592, l593, host)?;
                l594 = s_i32_0;
                let __t85 = l589;
                let __t86 = l590;
                let __t87 = l591;
                let __t88 = l594;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t85, __t86, __t87, __t88);
            } else {
            }
        }
        l595 = l4;
        l596 = 38i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l595, l596, host)?;
        'blk_126: {
            if s_i32_0 != 0 {
                l597 = l0;
                l598 = l1;
                l599 = l2;
                l600 = l7;
                l601 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l600, l601, host)?;
                l602 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l597, l598, l599, l602, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l603 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l603, 0u32)?;
                l604 = s_i32_0;
                l605 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l604, l605, host)?;
                'blk_127: {
                    if s_i32_0 != 0 {
                        l606 = 1i32;
                        let __t89 = l606;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t89);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l603, 0u32)?;
                l607 = s_i32_0;
                l608 = 23i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l607, l608, host)?;
                'blk_128: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                l609 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l603, 4u32)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 13usize, s_i32_0, host)?;
                l610 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l609, l610, host)?;
                l611 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l611, 5u32)?;
                'blk_129: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l611, 0u32)?;
                        l612 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                        l613 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l612, l613, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_130: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l611, 16u32)?;
                l614 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l614));
            } else {
            }
        }
        l615 = l4;
        l616 = 39i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l615, l616, host)?;
        'blk_131: {
            if s_i32_0 != 0 {
                l617 = l0;
                l618 = l1;
                l619 = l2;
                l620 = l7;
                l621 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l620, l621, host)?;
                l622 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l617, l618, l619, l622, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l623 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l623, 0u32)?;
                l624 = s_i32_0;
                l625 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l624, l625, host)?;
                'blk_132: {
                    if s_i32_0 != 0 {
                        l626 = 1i32;
                        let __t90 = l626;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t90);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
                l627 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l627, host)?;
                l628 = s_i64_0;
                l629 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 31usize, l628, l629, host)?;
                'blk_133: {
                    if s_i32_0 != 0 {
                        l630 = l5;
                        l631 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l630, l631, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_134: {
                    if s_i32_0 != 0 {
                        l632 = 1i32;
                        let __t91 = l632;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t91);
                    } else {
                    }
                }
                l634 = 1i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l634, host)?;
                l633 = s_i32_0;
                l635 = l627;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load(vm, 0, l635, 0u32)?;
                l636 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l635, 4u32)?;
                l637 = s_i32_0;
                l638 = 0i32;
                'blk_135: {
                    'blk_136: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l638, l637) != 0 {
                            break 'blk_135;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l636, ops::i32_mul(l638, 4i32)), 0u32)?;
                        l639 = s_i32_0;
                        'blk_137: {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                            l640 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l639, 4u32)?;
                            'blk_138: {
                                if s_i32_0 != 0 {
                                    l641 = l640;
                                    s_i32_0 = ops::i32_load(vm, 0, l639, 12u32)?;
                                    l642 = s_i32_0;
                                    l643 = l0;
                                    l644 = l1;
                                    l645 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l639, 8u32)?;
                                    l646 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l643, l644, l645, l646, host)?;
                                    l647 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                    l648 = s_i32_0;
                                    ops::i32_store(vm, 0, l648, 0u32, l642)?;
                                    ops::i32_store(vm, 0, l648, 4u32, l647)?;
                                    l649 = l648;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l650 = s_i32_0;
                                    ops::i32_store(vm, 0, l650, 0u32, ops::i32_add(l650, 16i32))?;
                                    ops::i32_store(vm, 0, l650, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l650, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l650, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l650, 16u32, l649)?;
                                    l651 = l650;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l641, l651, host)?;
                                    l640 = s_i32_0;
                                } else {
                                }
                            }
                            l652 = l0;
                            l653 = l1;
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            l654 = s_i32_0;
                            l655 = l640;
                            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                            l656 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                            l657 = s_i32_0;
                            ops::i32_store(vm, 0, l657, 0u32, l654)?;
                            ops::i32_store(vm, 0, l657, 4u32, l655)?;
                            ops::i32_store(vm, 0, l657, 8u32, l656)?;
                            l658 = l657;
                            s_i32_0 = ops::i32_load(vm, 0, l639, 16u32)?;
                            l659 = s_i32_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l652, l653, l658, l659, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l660 = s_i32_0;
                            l661 = l633;
                            l662 = l660;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l661, l662, host)?;
                            l633 = s_i32_0;
                        }
                        l638 = ops::i32_add(l638, 1i32);
                        continue 'blk_136;
                        break 'blk_136;
                    }
                }
                l663 = l5;
                l664 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l663, l664, host)?;
                'blk_139: {
                    if s_i32_0 != 0 {
                        l665 = l633;
                        l666 = l0;
                        l667 = l1;
                        l668 = l2;
                        l669 = l7;
                        l670 = 1i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l669, l670, host)?;
                        l671 = s_i32_0;
                        vm.enter_call()?;
                        let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l666, l667, l668, l671, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        l672 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l665, l672, host)?;
                        l633 = s_i32_0;
                    } else {
                    }
                }
                l673 = l633;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l673));
            } else {
            }
        }
        l674 = l4;
        l675 = 40i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l674, l675, host)?;
        'blk_140: {
            if s_i32_0 != 0 {
                l676 = l0;
                l677 = l1;
                l678 = l2;
                l679 = l7;
                l680 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l679, l680, host)?;
                l681 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_8ce24d35204b(vm, dispatch, g_map, c_map, l676, l677, l678, l681, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l682 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l682, 0u32)?;
                l683 = s_i32_0;
                l684 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l683, l684, host)?;
                'blk_141: {
                    if s_i32_0 != 0 {
                        l685 = 1i32;
                        let __t92 = l685;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t92);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l682, 0u32)?;
                l686 = s_i32_0;
                l687 = 19i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l686, l687, host)?;
                'blk_142: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l682, 0u32)?;
                        l688 = s_i32_0;
                        l689 = 20i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l688, l689, host)?;
                    }
                }
                'blk_143: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l682, 8u32)?;
                        l690 = s_i32_0;
                        l691 = 0i64;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l690, l691, host)?;
                        l692 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l692));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_8ce24d35204b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8ce24d35204b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_830ab139f5ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l1, l2, host)?;
    l3 = s_i64_0;
    l4 = 64i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, l4, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, s_i64_0, host)?;
    l5 = s_i32_0;
    l6 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_3: {
                s_i64_0 = ops::i64_load(vm, 0, l10, 0u32)?;
                l11 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                l12 = s_i64_0;
                l13 = l12;
                l14 = 0i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l15 = l11;
                        l16 = 127i64;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l15, l16, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                l17 = l5;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l11, host)?;
                                l18 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l17, l18, host)?;
                            } else {
                                l19 = l11;
                                l20 = 65536i64;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l19, l20, host)?;
                                'blk_6: {
                                    if s_i32_0 != 0 {
                                        l21 = l11;
                                        l22 = 2097151i64;
                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_7: {
                                    if s_i32_0 != 0 {
                                        l23 = l5;
                                        l24 = 240i32;
                                        l25 = l11;
                                        l26 = 18i32;
                                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l25, l26, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l27 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l27, host)?;
                                        l28 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l23, l28, host)?;
                                        l29 = l5;
                                        l30 = 128i32;
                                        l31 = l11;
                                        l32 = 12i32;
                                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l31, l32, host)?;
                                        l33 = s_i64_0;
                                        l34 = 63i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l33, l34, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l35 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l30, l35, host)?;
                                        l36 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l29, l36, host)?;
                                        l37 = l5;
                                        l38 = 128i32;
                                        l39 = l11;
                                        l40 = 6i32;
                                        s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l39, l40, host)?;
                                        l41 = s_i64_0;
                                        l42 = 63i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l41, l42, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l43 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l38, l43, host)?;
                                        l44 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l37, l44, host)?;
                                        l45 = l5;
                                        l46 = 128i32;
                                        l47 = l11;
                                        l48 = 63i64;
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l47, l48, host)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                        l49 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l46, l49, host)?;
                                        l50 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l45, l50, host)?;
                                    } else {
                                        l51 = l11;
                                        l52 = 2097152i64;
                                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l51, l52, host)?;
                                        'blk_8: {
                                            if s_i32_0 != 0 {
                                                l53 = l11;
                                                l54 = 67108863i64;
                                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l53, l54, host)?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                l55 = l5;
                                                l56 = 248i32;
                                                l57 = l11;
                                                l58 = 24i32;
                                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l57, l58, host)?;
                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                l59 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l56, l59, host)?;
                                                l60 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l55, l60, host)?;
                                                l61 = l5;
                                                l62 = 128i32;
                                                l63 = l11;
                                                l64 = 18i32;
                                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l63, l64, host)?;
                                                l65 = s_i64_0;
                                                l66 = 63i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l65, l66, host)?;
                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                l67 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l62, l67, host)?;
                                                l68 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l61, l68, host)?;
                                                l69 = l5;
                                                l70 = 128i32;
                                                l71 = l11;
                                                l72 = 12i32;
                                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l71, l72, host)?;
                                                l73 = s_i64_0;
                                                l74 = 63i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l73, l74, host)?;
                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                l75 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l70, l75, host)?;
                                                l76 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l69, l76, host)?;
                                                l77 = l5;
                                                l78 = 128i32;
                                                l79 = l11;
                                                l80 = 6i32;
                                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, l79, l80, host)?;
                                                l81 = s_i64_0;
                                                l82 = 63i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l81, l82, host)?;
                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                l83 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l78, l83, host)?;
                                                l84 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l77, l84, host)?;
                                                l85 = l5;
                                                l86 = 128i32;
                                                l87 = l11;
                                                l88 = 63i64;
                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l87, l88, host)?;
                                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_0, host)?;
                                                l89 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l86, l89, host)?;
                                                l90 = s_i32_0;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l85, l90, host)?;
                                            } else {
                                                l91 = l5;
                                                l92 = l10;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l91, l92, host)?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        l93 = l5;
                        l94 = l10;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l93, l94, host)?;
                    }
                }
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l95 = s_i32_0;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_67bf45b4cf26(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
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
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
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
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 2i32;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l2, l3, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l5;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
            l10 = s_i32_0;
            l11 = l10;
            l12 = 128i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l13 = l4;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, l10, host)?;
                    l14 = s_i64_0;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, l17, host)?;
                    l18 = l5;
                    l19 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l18, l19, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            l20 = l10;
            l21 = 240i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l20, l21, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l22 = l10;
                    l23 = 247i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l22, l23, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l24 = l5;
                    l25 = 4i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l24, l25, host)?;
                    l26 = s_i64_0;
                    l27 = l26;
                    l28 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l27, l28, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l29 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                    l34 = l0;
                    l35 = l5;
                    l36 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l35, l36, host)?;
                    l37 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l34, l37, host)?;
                    l38 = s_i32_0;
                    l39 = l0;
                    l40 = l5;
                    l41 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l40, l41, host)?;
                    l42 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l39, l42, host)?;
                    l43 = s_i32_0;
                    l44 = l0;
                    l45 = l5;
                    l46 = 3i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l45, l46, host)?;
                    l47 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l44, l47, host)?;
                    l48 = s_i32_0;
                    l49 = l38;
                    l50 = 192i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l49, l50, host)?;
                    l51 = s_i32_0;
                    l52 = 128i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l51, l52, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l53 = l43;
                            l54 = 192i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l53, l54, host)?;
                            l55 = s_i32_0;
                            l56 = 128i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l55, l56, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l57 = l48;
                                    l58 = 192i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l57, l58, host)?;
                                    l59 = s_i32_0;
                                    l60 = 128i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l59, l60, host)?;
                                }
                            }
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l61 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            l63 = l62;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store8(vm, 0, l64, 0u32, l61)?;
                            ops::i32_store(vm, 0, l64, 4u32, l63)?;
                            l65 = l64;
                            return Ok(l65);
                        } else {
                        }
                    }
                    l66 = l10;
                    l67 = 7i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l66, l67, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l68 = s_i64_0;
                    l69 = 18i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l68, l69, host)?;
                    l70 = s_i64_0;
                    l71 = l38;
                    vm.deduct_1(host)?;
                    l72 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l71, l72, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l73 = s_i64_0;
                    l74 = 12i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l73, l74, host)?;
                    l75 = s_i64_0;
                    l76 = l43;
                    l77 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l76, l77, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l78 = s_i64_0;
                    l79 = 6i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l78, l79, host)?;
                    l80 = s_i64_0;
                    l81 = l48;
                    l82 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l81, l82, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l83 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l80, l83, host)?;
                    l84 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l75, l84, host)?;
                    l85 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l70, l85, host)?;
                    l86 = s_i64_0;
                    l87 = l86;
                    l88 = 65536i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l87, l88, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l89 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                            l91 = l90;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store8(vm, 0, l92, 0u32, l89)?;
                            ops::i32_store(vm, 0, l92, 4u32, l91)?;
                            l93 = l92;
                            return Ok(l93);
                        } else {
                        }
                    }
                    l94 = l4;
                    l95 = l86;
                    l96 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l97 = s_i32_0;
                    ops::i64_store(vm, 0, l97, 0u32, l95)?;
                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                    l98 = l97;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l94, l98, host)?;
                    l5 = l26;
                    continue 'blk_2;
                } else {
                }
            }
            l99 = l10;
            l100 = 248i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l99, l100, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l101 = l10;
                    l102 = 251i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l101, l102, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l103 = l5;
                    l104 = 5i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l103, l104, host)?;
                    l105 = s_i64_0;
                    l106 = l105;
                    l107 = l1;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l106, l107, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l108 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                            l110 = l109;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store8(vm, 0, l111, 0u32, l108)?;
                            ops::i32_store(vm, 0, l111, 4u32, l110)?;
                            l112 = l111;
                            return Ok(l112);
                        } else {
                        }
                    }
                    l113 = l0;
                    l114 = l5;
                    l115 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l114, l115, host)?;
                    l116 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l113, l116, host)?;
                    l117 = s_i32_0;
                    l118 = l0;
                    l119 = l5;
                    l120 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l119, l120, host)?;
                    l121 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l118, l121, host)?;
                    l122 = s_i32_0;
                    l123 = l0;
                    l124 = l5;
                    l125 = 3i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l124, l125, host)?;
                    l126 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l123, l126, host)?;
                    l127 = s_i32_0;
                    l128 = l0;
                    l129 = l5;
                    l130 = 4i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l129, l130, host)?;
                    l131 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l128, l131, host)?;
                    l132 = s_i32_0;
                    l133 = l117;
                    l134 = 192i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l133, l134, host)?;
                    l135 = s_i32_0;
                    l136 = 128i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l135, l136, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l137 = l122;
                            l138 = 192i32;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l137, l138, host)?;
                            l139 = s_i32_0;
                            l140 = 128i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l139, l140, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l141 = l127;
                                    l142 = 192i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l141, l142, host)?;
                                    l143 = s_i32_0;
                                    l144 = 128i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l143, l144, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l145 = l132;
                                            l146 = 192i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l145, l146, host)?;
                                            l147 = s_i32_0;
                                            l148 = 128i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l147, l148, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l149 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            vm.deduct_1(host)?;
                            l150 = s_i32_0;
                            ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                            ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                            l151 = l150;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l152 = s_i32_0;
                            ops::i32_store8(vm, 0, l152, 0u32, l149)?;
                            ops::i32_store(vm, 0, l152, 4u32, l151)?;
                            l153 = l152;
                            return Ok(l153);
                        } else {
                        }
                    }
                    l154 = l10;
                    l155 = 3i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l154, l155, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l156 = s_i64_0;
                    l157 = 24i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l156, l157, host)?;
                    l158 = s_i64_0;
                    l159 = l117;
                    l160 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l159, l160, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l161 = s_i64_0;
                    l162 = 18i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l161, l162, host)?;
                    l163 = s_i64_0;
                    l164 = l122;
                    l165 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l164, l165, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l166 = s_i64_0;
                    l167 = 12i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l166, l167, host)?;
                    l168 = s_i64_0;
                    l169 = l127;
                    l170 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l169, l170, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l171 = s_i64_0;
                    l172 = 6i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l171, l172, host)?;
                    l173 = s_i64_0;
                    l174 = l132;
                    l175 = 63i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l174, l175, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
                    l176 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l173, l176, host)?;
                    l177 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l168, l177, host)?;
                    l178 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l163, l178, host)?;
                    l179 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l158, l179, host)?;
                    l180 = s_i64_0;
                    l181 = l180;
                    l182 = 2097152i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l181, l182, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l183 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l184 = s_i32_0;
                            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                            l185 = l184;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l186 = s_i32_0;
                            ops::i32_store8(vm, 0, l186, 0u32, l183)?;
                            ops::i32_store(vm, 0, l186, 4u32, l185)?;
                            l187 = l186;
                            return Ok(l187);
                        } else {
                        }
                    }
                    l188 = l4;
                    l189 = l180;
                    l190 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l191 = s_i32_0;
                    ops::i64_store(vm, 0, l191, 0u32, l189)?;
                    ops::i64_store(vm, 0, l191, 8u32, l190)?;
                    l192 = l191;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l188, l192, host)?;
                    l5 = l105;
                    continue 'blk_2;
                } else {
                }
            }
            l193 = l0;
            l194 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l193, l194, host)?;
            l195 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l195, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, s_i32_0, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    l196 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l197 = s_i32_0;
                    ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
                    ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
                    l198 = l197;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                    l199 = s_i32_0;
                    ops::i32_store8(vm, 0, l199, 0u32, l196)?;
                    ops::i32_store(vm, 0, l199, 4u32, l198)?;
                    l200 = l199;
                    return Ok(l200);
                } else {
                }
            }
            l201 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l195, 4u32)?;
            l202 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l201, l202, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l195, 8u32)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l203 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l4, host)?;
    l204 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
    l205 = s_i32_0;
    ops::i32_store8(vm, 0, l205, 0u32, l203)?;
    ops::i32_store(vm, 0, l205, 4u32, l204)?;
    l206 = l205;
    return Ok(l206);
    }

    #[inline(never)]
    pub fn f_bf44407c8113(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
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
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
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
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l2 = s_i64_0;
    l3 = l1;
    l4 = 5i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l7)?;
            ops::i32_store(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i64_store(vm, 0, l14, 16u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    l16 = l0;
    l17 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l18, host)?;
    l19 = s_i32_0;
    l20 = 260i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l20, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = l0;
            l22 = l1;
            l23 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l22, l23, host)?;
            l24 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l21, l24, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l25, host)?;
            l26 = s_i32_0;
            l27 = 262i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l26, l27, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l28 = l0;
                    l29 = l1;
                    l30 = 3i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l29, l30, host)?;
                    l31 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l28, l31, host)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
                    l33 = s_i32_0;
                    l34 = 263i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l33, l34, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l35 = 0i32;
            l36 = 0i64;
            l37 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l36, l37, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            l41 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l35)?;
            ops::i32_store(vm, 0, l42, 4u32, l38)?;
            ops::i32_store(vm, 0, l42, 8u32, l40)?;
            ops::i64_store(vm, 0, l42, 16u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = l0;
    l45 = l1;
    l46 = 2i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l45, l46, host)?;
    l47 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l44, l47, host)?;
    l48 = s_i32_0;
    l49 = l2;
    l50 = l1;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l49, l50, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, s_i64_0, host)?;
    l51 = s_i32_0;
    l53 = l1;
    l54 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l53, l54, host)?;
    l52 = s_i64_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            l55 = l52;
            l56 = l2;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l55, l56, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l57 = l0;
            l58 = l52;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l57, l58, host)?;
            l59 = s_i32_0;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l60, host)?;
            l61 = s_i32_0;
            l62 = l61;
            l63 = 261i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l62, l63, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l64 = 1i32;
                    l65 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l51, host)?;
                    l66 = s_i32_0;
                    l67 = l52;
                    l68 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l67, l68, host)?;
                    l69 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store8(vm, 0, l70, 0u32, l64)?;
                    ops::i32_store(vm, 0, l70, 4u32, l65)?;
                    ops::i32_store(vm, 0, l70, 8u32, l66)?;
                    ops::i64_store(vm, 0, l70, 16u32, l69)?;
                    l71 = l70;
                    return Ok(l71);
                } else {
                }
            }
            l72 = l61;
            l73 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l72, l73, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l74 = l52;
                    l75 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l74, l75, host)?;
                    l76 = s_i64_0;
                    l77 = l76;
                    l78 = l2;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l77, l78, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l79 = 0i32;
                            l80 = 0i64;
                            l81 = 0i64;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l80, l81, host)?;
                            l82 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                            l84 = l83;
                            l85 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store8(vm, 0, l86, 0u32, l79)?;
                            ops::i32_store(vm, 0, l86, 4u32, l82)?;
                            ops::i32_store(vm, 0, l86, 8u32, l84)?;
                            ops::i64_store(vm, 0, l86, 16u32, l85)?;
                            l87 = l86;
                            return Ok(l87);
                        } else {
                        }
                    }
                    l88 = l51;
                    l89 = l0;
                    l90 = l76;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l89, l90, host)?;
                    l91 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l88, l91, host)?;
                    l92 = l52;
                    l93 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l92, l93, host)?;
                    l52 = s_i64_0;
                } else {
                    l94 = l51;
                    l95 = l59;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l94, l95, host)?;
                    l96 = l52;
                    l97 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l96, l97, host)?;
                    l52 = s_i64_0;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l98 = 0i32;
    l99 = 0i64;
    l100 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l99, l100, host)?;
    l101 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
    l103 = l102;
    l104 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
    l105 = s_i32_0;
    ops::i32_store8(vm, 0, l105, 0u32, l98)?;
    ops::i32_store(vm, 0, l105, 4u32, l101)?;
    ops::i32_store(vm, 0, l105, 8u32, l103)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l105, 16u32, l104)?;
    l106 = l105;
    return Ok(l106);
    }

    #[inline(never)]
    pub fn f_09e9e891e326(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i32_0;
    l6 = l5;
    l7 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = 1i64;
            return Ok(l8);
        } else {
        }
    }
    l9 = l5;
    l10 = 194i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = 0i64;
            return Ok(l11);
        } else {
        }
    }
    l12 = l5;
    l13 = 224i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l12, l13, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 2i64;
            return Ok(l14);
        } else {
        }
    }
    l15 = l5;
    l16 = 240i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l15, l16, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = 3i64;
            return Ok(l17);
        } else {
        }
    }
    l18 = l5;
    l19 = 248i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 4i64;
            return Ok(l20);
        } else {
        }
    }
    l21 = l5;
    l22 = 252i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l22, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l23 = 5i64;
            return Ok(l23);
        } else {
        }
    }
    l24 = l5;
    l25 = 254i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l24, l25, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l26 = 6i64;
            return Ok(l26);
        } else {
        }
    }
    l27 = l5;
    l28 = 254i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l27, l28, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l29 = 7i64;
            return Ok(l29);
        } else {
        }
    }
    l30 = l1;
    l31 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l30, l31, host)?;
    l32 = s_i64_0;
    l33 = l32;
    l34 = l2;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l35 = 0i64;
            return Ok(l35);
        } else {
        }
    }
    l36 = l0;
    l37 = l32;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l36, l37, host)?;
    l38 = s_i32_0;
    l39 = l38;
    l40 = 192i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l39, l40, host)?;
    l41 = s_i32_0;
    l42 = 128i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l41, l42, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l43 = 0i64;
            return Ok(l43);
        } else {
        }
    }
    l44 = 8i64;
    l45 = l38;
    l46 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l45, l46, host)?;
    l47 = s_i32_0;
    l48 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l47, l48, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, s_i32_0, host)?;
    l49 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, l49, host)?;
    l50 = s_i64_0;
    return Ok(l50);
    }

    #[inline(never)]
    pub fn f_ad3d5aa464eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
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
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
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
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i64 = 0i64;
    let mut l200: i64 = 0i64;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = s_i64_0;
    l2 = l1;
    l3 = 20i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store8(vm, 0, l8, 1u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = l1;
    l11 = 4i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l10, l11, host)?;
    l12 = s_i64_0;
    l13 = l0;
    l14 = 0i64;
    l15 = 16i64;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l13, l14, l15, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 16i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 16i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l17, 16u32, -8753712395831701260i64)?;
    ops::i64_store(vm, 0, l17, 24u32, -8681654801726664460i64)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, l18, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l19 = l0;
            l20 = l12;
            l21 = l1;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l19, l20, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l23, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l23, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l23, 18u32, 132i32)?;
            ops::i32_store8(vm, 0, l23, 19u32, 133i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l22, l24, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l25 = 0i32;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l25)?;
            ops::i32_store8(vm, 0, l29, 1u32, l26)?;
            ops::i32_store(vm, 0, l29, 4u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 16i64, host)?;
    l31 = s_i32_0;
    l32 = 16i64;
    l33 = 0i32;
    l34 = 0i32;
    l35 = 16i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            l36 = l35;
            l37 = l12;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l36, l37, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            l38 = l0;
            l39 = l35;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l38, l39, host)?;
            l40 = s_i32_0;
            l41 = l40;
            l42 = 244i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l41, l42, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l43 = l35;
                    l44 = 4i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l43, l44, host)?;
                    l45 = s_i64_0;
                    l46 = l45;
                    l47 = l12;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l46, l47, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l48 = 0i32;
                            l49 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                            l51 = l50;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l52 = s_i32_0;
                            ops::i32_store8(vm, 0, l52, 0u32, l48)?;
                            ops::i32_store8(vm, 0, l52, 1u32, l49)?;
                            ops::i32_store(vm, 0, l52, 4u32, l51)?;
                            l53 = l52;
                            return Ok(l53);
                        } else {
                        }
                    }
                    l54 = l0;
                    l55 = l35;
                    l56 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l55, l56, host)?;
                    l57 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l54, l57, host)?;
                    l58 = s_i32_0;
                    l59 = l58;
                    l60 = 131i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l59, l60, host)?;
                    l61 = s_i32_0;
                    l62 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l61, l62, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l63 = l0;
                            l64 = l35;
                            l65 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l64, l65, host)?;
                            l66 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l63, l66, host)?;
                            l67 = s_i32_0;
                            l68 = l67;
                            l69 = 144i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l68, l69, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l70 = l0;
                                    l71 = l35;
                                    l72 = 3i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l71, l72, host)?;
                                    l73 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l70, l73, host)?;
                                    l74 = s_i32_0;
                                    l75 = l58;
                                    l76 = 131i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l75, l76, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            l77 = l74;
                                            l78 = 191i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l77, l78, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l33 = 1i32;
                                            l79 = l35;
                                            l80 = l32;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l79, l80, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l81 = l31;
                                                    l82 = l0;
                                                    l83 = l32;
                                                    l84 = l35;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l82, l83, l84, host)?;
                                                    l85 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l81, l85, host)?;
                                                } else {
                                                }
                                            }
                                            l35 = l45;
                                            l32 = l35;
                                            l86 = l35;
                                            l87 = l12;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l86, l87, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l88 = 0i32;
                                                    l89 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l90 = s_i32_0;
                                                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                                                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                                                    l91 = l90;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l92 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l92, 0u32, l88)?;
                                                    ops::i32_store8(vm, 0, l92, 1u32, l89)?;
                                                    ops::i32_store(vm, 0, l92, 4u32, l91)?;
                                                    l93 = l92;
                                                    return Ok(l93);
                                                } else {
                                                }
                                            }
                                            l94 = l0;
                                            l95 = l35;
                                            l96 = l12;
                                            s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 16usize, l94, l95, l96, host)?;
                                            l97 = s_i64_0;
                                            l98 = l97;
                                            l99 = 0i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l98, l99, host)?;
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    vm.deduct_1(host)?;
                                                    l100 = l35;
                                                    l101 = l97;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l100, l101, host)?;
                                                    l102 = s_i64_0;
                                                    l103 = l12;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l102, l103, host)?;
                                                }
                                            }
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    l104 = 0i32;
                                                    l105 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l106 = s_i32_0;
                                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                                    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                                    l107 = l106;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l108 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l108, 0u32, l104)?;
                                                    ops::i32_store8(vm, 0, l108, 1u32, l105)?;
                                                    ops::i32_store(vm, 0, l108, 4u32, l107)?;
                                                    l109 = l108;
                                                    return Ok(l109);
                                                } else {
                                                }
                                            }
                                            l110 = l0;
                                            l111 = l35;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l110, l111, host)?;
                                            l112 = s_i32_0;
                                            l113 = l112;
                                            l114 = 249i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l113, l114, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    l34 = 1i32;
                                                } else {
                                                    l115 = l112;
                                                    l116 = 248i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l115, l116, host)?;
                                                    'blk_17: {
                                                        if s_i32_0 != 0 {
                                                            l117 = l0;
                                                            l118 = l35;
                                                            l119 = 1i64;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l118, l119, host)?;
                                                            l120 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l117, l120, host)?;
                                                            l121 = s_i32_0;
                                                            l122 = l121;
                                                            l123 = 140i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l122, l123, host)?;
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l124 = l121;
                                                                    l125 = 140i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l124, l125, host)?;
                                                                    'blk_19: {
                                                                        if s_i32_0 != 0 {
                                                                            l126 = l0;
                                                                            l127 = l35;
                                                                            l128 = 2i64;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l127, l128, host)?;
                                                                            l129 = s_i64_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l126, l129, host)?;
                                                                            l130 = s_i32_0;
                                                                            l131 = 176i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l130, l131, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            'blk_20: {
                                                                if s_i32_0 != 0 {
                                                                    l34 = 1i32;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                }
                                            }
                                            l132 = l35;
                                            l133 = l97;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l132, l133, host)?;
                                            l35 = s_i64_0;
                                            continue 'blk_5;
                                        } else {
                                        }
                                    }
                                    l134 = l58;
                                    l135 = 132i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l134, l135, host)?;
                                    'blk_21: {
                                        if s_i32_0 != 0 {
                                            l136 = l74;
                                            l137 = 133i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l136, l137, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                            l138 = 0i32;
                                            l139 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l140 = s_i32_0;
                                            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                                            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                                            l141 = l140;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l142 = s_i32_0;
                                            ops::i32_store8(vm, 0, l142, 0u32, l138)?;
                                            ops::i32_store8(vm, 0, l142, 1u32, l139)?;
                                            ops::i32_store(vm, 0, l142, 4u32, l141)?;
                                            l143 = l142;
                                            return Ok(l143);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l35 = l45;
                } else {
                    l144 = l40;
                    l145 = 248i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l144, l145, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l146 = l35;
                            l147 = 5i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l146, l147, host)?;
                            l148 = s_i64_0;
                            l149 = l148;
                            l150 = l12;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l149, l150, host)?;
                            'blk_24: {
                                if s_i32_0 != 0 {
                                    l151 = 0i32;
                                    l152 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l153 = s_i32_0;
                                    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
                                    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
                                    l154 = l153;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l155 = s_i32_0;
                                    ops::i32_store8(vm, 0, l155, 0u32, l151)?;
                                    ops::i32_store8(vm, 0, l155, 1u32, l152)?;
                                    ops::i32_store(vm, 0, l155, 4u32, l154)?;
                                    l156 = l155;
                                    return Ok(l156);
                                } else {
                                }
                            }
                            l157 = l0;
                            l158 = l35;
                            l159 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l158, l159, host)?;
                            l160 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l157, l160, host)?;
                            l161 = s_i32_0;
                            l162 = l161;
                            l163 = 140i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l162, l163, host)?;
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l164 = l161;
                                    l165 = 140i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l164, l165, host)?;
                                    'blk_26: {
                                        if s_i32_0 != 0 {
                                            l166 = l0;
                                            l167 = l35;
                                            l168 = 2i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l167, l168, host)?;
                                            l169 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l166, l169, host)?;
                                            l170 = s_i32_0;
                                            l171 = 176i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l170, l171, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l34 = 1i32;
                                } else {
                                }
                            }
                            l35 = l148;
                        } else {
                            l172 = l40;
                            l173 = 128i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l172, l173, host)?;
                            'blk_28: {
                                if s_i32_0 != 0 {
                                    l174 = l35;
                                    l175 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l174, l175, host)?;
                                    l35 = s_i64_0;
                                } else {
                                    l176 = l0;
                                    l177 = l35;
                                    l178 = l12;
                                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 16usize, l176, l177, l178, host)?;
                                    l179 = s_i64_0;
                                    l180 = l179;
                                    l181 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l180, l181, host)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l182 = l35;
                                            l183 = l179;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l182, l183, host)?;
                                            l184 = s_i64_0;
                                            l185 = l12;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l184, l185, host)?;
                                        }
                                    }
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l186 = 0i32;
                                            l187 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l188 = s_i32_0;
                                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                            l189 = l188;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l190 = s_i32_0;
                                            ops::i32_store8(vm, 0, l190, 0u32, l186)?;
                                            ops::i32_store8(vm, 0, l190, 1u32, l187)?;
                                            ops::i32_store(vm, 0, l190, 4u32, l189)?;
                                            l191 = l190;
                                            return Ok(l191);
                                        } else {
                                        }
                                    }
                                    l192 = l40;
                                    l193 = 249i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l192, l193, host)?;
                                    'blk_31: {
                                        if s_i32_0 != 0 {
                                            l34 = 1i32;
                                        } else {
                                        }
                                    }
                                    l194 = l35;
                                    l195 = l179;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l194, l195, host)?;
                                    l35 = s_i64_0;
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l33, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l196 = 1i32;
            l197 = l34;
            l198 = l0;
            l199 = 16i64;
            l200 = l12;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l198, l199, l200, host)?;
            l201 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l202 = s_i32_0;
            ops::i32_store8(vm, 0, l202, 0u32, l196)?;
            ops::i32_store8(vm, 0, l202, 1u32, l197)?;
            ops::i32_store(vm, 0, l202, 4u32, l201)?;
            l203 = l202;
            return Ok(l203);
        } else {
        }
    }
    l204 = l12;
    l205 = l32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l204, l205, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            l206 = l31;
            l207 = l0;
            l208 = l32;
            l209 = l12;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l207, l208, l209, host)?;
            l210 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l206, l210, host)?;
        } else {
        }
    }
    l211 = 1i32;
    vm.deduct_1(host)?;
    l212 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l31, host)?;
    l213 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l214 = s_i32_0;
    ops::i32_store8(vm, 0, l214, 0u32, l211)?;
    ops::i32_store8(vm, 0, l214, 1u32, l212)?;
    ops::i32_store(vm, 0, l214, 4u32, l213)?;
    l215 = l214;
    return Ok(l215);
    }

    #[inline(never)]
    pub fn f_833791b44da0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i64_gt_u(l1, l2) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    l3 = ops::i32_wrap_i64(ops::i64_sub(l2, l1));
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l4 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(s_i32_1, ops::i32_wrap_i64(l1)))?;
    ops::i32_store(vm, 0, l4, 4u32, l3)?;
    ops::i32_store(vm, 0, l4, 8u32, l3)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_f8485933d3c0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eq(l0, l1) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_2: {
        if ops::i32_ne(l2, s_i32_1) != 0 {
            return Ok(1i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eq(l5, l2) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, l5), 0u32)?;
            s_i32_1 = ops::i32_load8_u(vm, 0, ops::i32_add(l4, l5), 0u32)?;
            'blk_5: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    return Ok(1i32);
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_84f8257a4c66(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    return Ok(ops::i32_and(ops::i32_sub(l0, l1), 255i32));
    }

    #[inline(never)]
    pub fn f_db32e1b4122d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, 0i32) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l2 = s_i32_0;
    'blk_2: {
        if ops::i32_gt_u(l2, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            l5 = s_i32_0;
            l6 = ops::i64_add(ops::i64_extend_i32_u(l3), ops::i64_extend_i32_u(l2));
            'blk_3: {
                if ops::i64_gt_u(l6, 2147417856i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l7 = ops::i32_wrap_i64(l6);
            'blk_4: {
                if ops::i32_gt_u(l7, l4) != 0 {
                    'blk_5: {
                        if ops::i32_gt_u(l4, 1073708928i32) != 0 {
                            l8 = 2147417856i32;
                        } else {
                            l8 = ops::i32_shl(l4, 1i32);
                        }
                    }
                    'blk_6: {
                        if ops::i32_lt_u(l8, l7) != 0 {
                            l8 = l7;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, l8, host)?;
                    l9 = s_i32_0;
                    'blk_7: {
                        if ops::i32_gt_u(l3, 0i32) != 0 {
                            vm.memory_copy(0, 0, l9, l5, l3, host)?;
                        }
                    }
                    ops::i32_store(vm, 0, l0, 0u32, l9)?;
                    ops::i32_store(vm, 0, l0, 8u32, l8)?;
                    l5 = l9;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
            vm.memory_copy(0, 0, ops::i32_add(l5, l3), s_i32_1, l2, host)?;
            ops::i32_store(vm, 0, l0, 4u32, l7)?;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_dd5b93622194(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = ops::i64_extend_i32_u(l0);
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_e289185a488c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = ops::i64_extend_i32_u(ops::i32_and(l0, 255i32));
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_5ad0ab8754b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            l1 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l2 = s_i64_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i64_store(vm, 0, l4, 8u32, l2)?;
            ops::i32_store8(vm, 0, l4, 16u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            l6 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i64_store(vm, 0, l8, 8u32, l6)?;
            ops::i32_store8(vm, 0, l8, 16u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_543c475616c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 4294967295i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l2 = s_i32_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_449070cf0f2f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 255i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l2 = s_i32_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store8(vm, 0, l4, 1u32, l2)?;
            ops::i32_store8(vm, 0, l4, 2u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 1u32, l6)?;
            ops::i32_store8(vm, 0, l8, 2u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_1eeea372d6b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 9223372036854775807i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, s_i64_0, host)?;
            l2 = s_i64_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i64_store(vm, 0, l4, 8u32, l2)?;
            ops::i32_store8(vm, 0, l4, 16u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            l6 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i64_store(vm, 0, l8, 8u32, l6)?;
            ops::i32_store8(vm, 0, l8, 16u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_a5b67704aaef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = ops::i64_le_u(s_i64_0, 2147483647i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l2 = s_i32_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_e02f22d19586(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_ge_s(l0, 0i64) != 0 {
            l1 = 1i32;
            s_i64_0 = dispatch.call_p_i64_ret_i64(vm, c_map, 1usize, l0, host)?;
            l2 = s_i64_0;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l1)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_66006b659e6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_s(l0, 0i32) != 0 {
            l1 = 1i32;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            l2 = s_i64_0;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l1)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_1d9120c955b6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_13515ebcb67a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = ops::i32_eqz(s_i32_0);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_fe209c5586cd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    'blk_1: {
        if ops::i64_ne(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d65e45f01956(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l0, host)?;
    l2 = ops::i32_eqz(s_i32_0);
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_8dbf2ea5a938_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l1;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_8dbf2ea5a938(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8dbf2ea5a938_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2aaeae48a362(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = ops::i64_add(s_i64_0, s_i64_1);
    s_i64_1 = ops::i64_load(vm, 0, l0, 0u32)?;
    'blk_1: {
        if ops::i64_lt_u(l2, s_i64_1) != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = ops::i64_add(ops::i64_add(s_i64_0, s_i64_1), l3);
    l5 = l2;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_922803e8dfe8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = ops::i64_sub(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i64_lt_u(s_i64_0, s_i64_1) != 0 {
            s_i64_0 = 1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l4 = ops::i64_sub(ops::i64_sub(s_i64_0, s_i64_1), l3);
    l5 = l2;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_1905e0e59aa1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 4294967295i64;
    l3 = ops::i64_and(l0, l2);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l0, 32i32, host)?;
    l4 = s_i64_0;
    l5 = ops::i64_and(l1, l2);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l1, 32i32, host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l5, host)?;
    l7 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l3, l6, host)?;
    l8 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l5, host)?;
    l9 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l4, l6, host)?;
    l10 = s_i64_0;
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l7, 32i32, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, ops::i64_and(l8, l2), host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_0, ops::i64_and(l9, l2), host)?;
    l11 = s_i64_0;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, ops::i64_and(l11, l2), 32i32, host)?;
    l12 = ops::i64_or(ops::i64_and(l7, l2), s_i64_1);
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l8, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l9, 32i32, host)?;
    s_i64_3 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l11, 32i32, host)?;
    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_2, s_i64_3, host)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, s_i64_1, s_i64_2, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l10, s_i64_1, host)?;
    l13 = s_i64_0;
    l14 = l12;
    l15 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_3804ae0acb15(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    s_i64_0 = ops::i64_mul(s_i64_0, s_i64_1);
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_add(s_i64_0, ops::i64_mul(s_i64_1, s_i64_2));
    s_i64_0 = ops::i64_load(vm, 0, l2, 0u32)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l5 = ops::i64_add(s_i64_0, l3);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_1be53d8046eb_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    let __t0 = s_i32_0;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_1be53d8046eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1be53d8046eb_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e78373dac832_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e78373dac832(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_e78373dac832_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b0e7b74973a2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l2, 0i64) != 0 {
            s_i32_0 = ops::i64_ne(l3, 0i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, s_i64_1, host)?;
    l5 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, s_i64_0, l3, host)?;
    l6 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l2, s_i64_1, host)?;
    l7 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l7, 8u32)?;
    l8 = ops::i64_or(s_i64_0, s_i64_1);
    'blk_3: {
        if ops::i64_ne(l8, 0i64) != 0 {
            l9 = 0i32;
            return Ok(l9);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l6, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l7, 0u32)?;
    l10 = ops::i64_or(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l5, 8u32)?;
    l11 = ops::i64_add(s_i64_0, l10);
    s_i64_1 = ops::i64_load(vm, 0, l5, 8u32)?;
    l12 = ops::i64_ge_u(l11, s_i64_1);
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_05e1f60998d4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    l3 = ops::i32_eqz(s_i32_0);
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_8adec88d2a0e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            l4 = l2;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_f99c33123c2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l7 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_bf4b43924e3c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = ops::i64_and(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = ops::i64_and(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_4307a4f589ee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = ops::i64_or(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = ops::i64_or(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_f335d91e911c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = ops::i64_xor(s_i64_0, s_i64_1);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_b4e42692cbc4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = ops::i64_xor(s_i64_0, -1i64);
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = ops::i64_xor(s_i64_0, -1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_30e5d26495ad(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i32_eq(l1, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            'blk_2: {
                if ops::i32_lt_u(l1, 64i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l2, l1, host)?;
                    l4 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, l1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 64i32, l1, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l2, s_i32_2, host)?;
                    l5 = ops::i64_or(s_i64_0, s_i64_1);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i64_store(vm, 0, l6, 0u32, l4)?;
                    ops::i64_store(vm, 0, l6, 8u32, l5)?;
                    s_i32_0 = l6;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 64i32) != 0 {
                            l7 = 0i64;
                            l8 = l2;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l9 = s_i32_0;
                            ops::i64_store(vm, 0, l9, 0u32, l7)?;
                            ops::i64_store(vm, 0, l9, 8u32, l8)?;
                            s_i32_0 = l9;
                        } else {
                            l10 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l2, s_i32_1, host)?;
                            l11 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l12 = s_i32_0;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = l12;
                        }
                    }
                }
            }
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_e0bfecc4511c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i32_eq(l1, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            'blk_2: {
                if ops::i32_lt_u(l1, 64i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l2, l1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 64i32, l1, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 3usize, l3, s_i32_2, host)?;
                    l4 = ops::i64_or(s_i64_0, s_i64_1);
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, l1, host)?;
                    l5 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l6 = s_i32_0;
                    ops::i64_store(vm, 0, l6, 0u32, l4)?;
                    ops::i64_store(vm, 0, l6, 8u32, l5)?;
                    s_i32_0 = l6;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 64i32) != 0 {
                            l7 = l3;
                            l8 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l9 = s_i32_0;
                            ops::i64_store(vm, 0, l9, 0u32, l7)?;
                            ops::i64_store(vm, 0, l9, 8u32, l8)?;
                            s_i32_0 = l9;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
                            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l3, s_i32_1, host)?;
                            l10 = s_i64_0;
                            l11 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l12 = s_i32_0;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            s_i32_0 = l12;
                        }
                    }
                }
            }
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_ae8476b9188b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_f8367d1298ab_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = ops::i32_and(l1, 127i32);
    'blk_1: {
        if ops::i32_eq(l2, 0i32) != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, 128i32, l2, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, s_i32_2, host)?;
            let __t0 = s_i32_0;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
        }
    }
    l3 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
    }

    #[inline(never)]
    pub fn f_f8367d1298ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f8367d1298ab_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3e24d6682e9c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            s_i32_0 = ops::i32_wrap_i64(ops::i64_clz(l1));
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, 64i32, ops::i32_wrap_i64(ops::i64_clz(s_i64_1)), host)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_d138fcd4188e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l1, 0i64) != 0 {
            s_i32_0 = ops::i32_wrap_i64(ops::i64_ctz(l1));
        } else {
            s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, 64i32, ops::i32_wrap_i64(ops::i64_ctz(s_i64_1)), host)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_e496e861a778(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, ops::i32_wrap_i64(ops::i64_popcnt(s_i64_0)), ops::i32_wrap_i64(ops::i64_popcnt(s_i64_1)), host)?;
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_3703e1ea6014(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, s_i64_0, l1, host)?;
            s_i64_0 = ops::i64_and(s_i64_0, 1i64);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 64i32, host)?;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, s_i64_0, s_i32_1, host)?;
            s_i64_0 = ops::i64_and(s_i64_0, 1i64);
        }
    }
    l2 = s_i64_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_4c37e22d5ea9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 1i64, l1, host)?;
            l2 = ops::i64_or(s_i64_0, s_i64_1);
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l5 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 64i32, host)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, 1i64, s_i32_2, host)?;
            l6 = ops::i64_or(s_i64_0, s_i64_1);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        }
    }
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_5a859c017e0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l2)?;
            ops::i32_store(vm, 0, l6, 4u32, l3)?;
            ops::i32_store(vm, 0, l6, 8u32, l4)?;
            ops::i32_store8(vm, 0, l6, 12u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            l10 = l0;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l8)?;
            ops::i32_store(vm, 0, l12, 4u32, l9)?;
            ops::i32_store(vm, 0, l12, 8u32, l10)?;
            ops::i32_store8(vm, 0, l12, 12u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_3: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
            s_i32_0 = ops::i64_eq(s_i64_0, 0i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            l14 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
            l15 = s_i64_0;
            l16 = 1i32;
            s_i64_0 = ops::i64_div_u(l14, l15)?;
            l17 = s_i64_0;
            l18 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            s_i64_0 = ops::i64_rem_u(l14, l15)?;
            l21 = s_i64_0;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l16)?;
            ops::i32_store(vm, 0, l26, 4u32, l20)?;
            ops::i32_store(vm, 0, l26, 8u32, l24)?;
            ops::i32_store8(vm, 0, l26, 12u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l28 = s_i32_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l29 = s_i32_0;
    l30 = 127i32;
    l31 = i64::MIN;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_ge_s(l30, 0i32)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l30, host)?;
            l32 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
            l33 = ops::i64_ne(ops::i64_and(s_i64_0, l31), 0i64);
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 5usize, l0, l32, host)?;
            l34 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, 1i32, host)?;
            l35 = l34;
            l36 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l37, host)?;
            l29 = s_i32_0;
            'blk_7: {
                if l33 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l29, l1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l29, l1, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l28, l32, host)?;
                    l28 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l30, 1i32, host)?;
            l30 = s_i32_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l38 = 1i32;
    l39 = l28;
    l40 = l29;
    l41 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store8(vm, 0, l42, 0u32, l38)?;
    ops::i32_store(vm, 0, l42, 4u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l40)?;
    ops::i32_store8(vm, 0, l42, 12u32, l41)?;
    l43 = l42;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_73cf63cf5de4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l6 = s_i32_0;
    ops::i32_store8(vm, 0, l6, 0u32, l3)?;
    ops::i32_store(vm, 0, l6, 4u32, l4)?;
    ops::i32_store8(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_8efe510c511d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 12u32)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l6 = s_i32_0;
    ops::i32_store8(vm, 0, l6, 0u32, l3)?;
    ops::i32_store(vm, 0, l6, 4u32, l4)?;
    ops::i32_store8(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_22dd74a6966e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
        }
    }
    l3 = s_i32_0;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_44d49aea9e48_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l0, 8u32)?;
    let __t0 = s_i64_0;
    let __t1 = s_i64_1;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_44d49aea9e48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_44d49aea9e48_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0ad35ae415c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 1114112i64, ops::i64_extend_i32_u(l0), host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_e35c60480e6f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 2228224i64, ops::i64_extend_i32_u(l0), host)?;
    l1 = s_i64_0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_bf0924e29311_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            s_i32_0 = 517i32;
        } else {
            s_i32_0 = 518i32;
        }
    }
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_bf0924e29311(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_bf0924e29311_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0f10e0a30bb9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_ae102363b7e9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 1114112i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_57f7b3f30fad(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_917f968a4d01(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_0, 2228224i64, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_1b64c0e3645d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            'blk_2: {
                if ops::i64_le_u(l1, 127i64) != 0 {
                    s_i64_0 = 1i64;
                } else {
                    'blk_3: {
                        if ops::i64_le_u(l1, 2047i64) != 0 {
                            s_i64_0 = 2i64;
                        } else {
                            'blk_4: {
                                if ops::i64_le_u(l1, 65535i64) != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    'blk_5: {
                                        if ops::i64_le_u(l1, 2097151i64) != 0 {
                                            s_i64_0 = 4i64;
                                        } else {
                                            'blk_6: {
                                                if ops::i64_le_u(l1, 67108863i64) != 0 {
                                                    s_i64_0 = 5i64;
                                                } else {
                                                    'blk_7: {
                                                        if ops::i64_le_u(l1, 2147483647i64) != 0 {
                                                            s_i64_0 = 6i64;
                                                        } else {
                                                            'blk_8: {
                                                                if ops::i64_le_u(l1, 68719476735i64) != 0 {
                                                                    s_i64_0 = 7i64;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                                                                    l3 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 128i32, l3, host)?;
                                                                    l4 = s_i32_0;
                                                                    'blk_9: {
                                                                        if ops::i32_le_u(l4, 38i32) != 0 {
                                                                            s_i32_0 = 0i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 38i32, host)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 5i32, host)?;
                                                                            s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
                                                                        }
                                                                    }
                                                                    l5 = s_i32_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l5), host)?;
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
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 128i32, l6, host)?;
            l7 = s_i32_0;
            'blk_10: {
                if ops::i32_le_u(l7, 38i32) != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, 38i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 5i32, host)?;
                    s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
                }
            }
            l8 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l8), host)?;
        }
    }
    l9 = s_i64_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_069bfa53719d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            s_i32_0 = ops::i64_le_u(l2, 127i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_3: {
        if ops::i64_eq(l3, 0i64) != 0 {
            s_i32_0 = ops::i64_le_u(l2, 68719476735i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            l5 = 192i32;
            'blk_5: {
                if ops::i64_le_u(l2, 2047i64) != 0 {
                } else {
                    'blk_6: {
                        if ops::i64_le_u(l2, 65535i64) != 0 {
                            l4 = 2i32;
                            l5 = 224i32;
                        } else {
                            'blk_7: {
                                if ops::i64_le_u(l2, 2097151i64) != 0 {
                                    l4 = 3i32;
                                    l5 = 240i32;
                                } else {
                                    'blk_8: {
                                        if ops::i64_le_u(l2, 67108863i64) != 0 {
                                            l4 = 4i32;
                                            l5 = 248i32;
                                        } else {
                                            'blk_9: {
                                                if ops::i64_le_u(l2, 2147483647i64) != 0 {
                                                    l4 = 5i32;
                                                    l5 = 252i32;
                                                } else {
                                                    l4 = 6i32;
                                                    l5 = 254i32;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 6i32, host)?;
            l6 = s_i32_0;
            s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l2, l6, host)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(l5, s_i32_2), 255i32), host)?;
            l7 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_lt_u(l7, l4)) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 1i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l7, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 6i32, host)?;
                    l8 = s_i32_0;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l2, l8, host)?;
                    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_2, 63i64), host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, 1i32, host)?;
                    l7 = s_i32_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, 128i32, l10, host)?;
    l11 = s_i32_0;
    'blk_12: {
        if ops::i32_le_u(l11, 38i32) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, 38i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 5i32, host)?;
            s_i32_0 = ops::i32_div_u(s_i32_0, 6i32)?;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, 6i32, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, 6i32, host)?;
    l14 = s_i32_0;
    'blk_13: {
        if ops::i32_lt_u(l14, 128i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, l14, host)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_0, 3i64), host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l15 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 255i32, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l12, host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_2, 2i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, ops::i32_and(ops::i32_or(s_i32_2, l15), 255i32)), 255i32), host)?;
    l16 = 0i32;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_lt_u(l16, l13)) != 0 {
                break 'blk_14;
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, 1i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l16, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, 6i32, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, l17, host)?;
            l18 = s_i32_0;
            s_i64_2 = ops::i64_load(vm, 0, l18, 0u32)?;
            s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(s_i64_2, 63i64), host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, 1i32, host)?;
            l16 = s_i32_0;
            continue 'blk_15;
            break 'blk_15;
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_afc9c260653b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_ecbcd2f7b6b1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), 4i64), 64i64), host)?;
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
                s_i64_0 = ops::i64_load(vm, 0, l6, 0u32)?;
                l7 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
                l8 = s_i64_0;
                'blk_4: {
                    if ops::i64_eq(l8, 0i64) != 0 {
                        'blk_5: {
                            if ops::i64_le_u(l7, 127i64) != 0 {
                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l7, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, s_i32_1, host)?;
                            } else {
                                'blk_6: {
                                    if ops::i64_ge_u(l7, 65536i64) != 0 {
                                        s_i32_0 = ops::i64_le_u(l7, 2097151i64);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_7: {
                                    if s_i32_0 != 0 {
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 18i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(240i32, s_i32_2), 255i32), host)?;
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 12i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                        s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 6i32, host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                        s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(l7, 63i64), host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                    } else {
                                        'blk_8: {
                                            if ops::i64_ge_u(l7, 2097152i64) != 0 {
                                                s_i32_0 = ops::i64_le_u(l7, 67108863i64);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_9: {
                                            if s_i32_0 != 0 {
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 24i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_2, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(248i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 18i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 12i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l7, 6i32, host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(s_i64_2, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                                s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_and(l7, 63i64), host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, ops::i32_and(ops::i32_or(128i32, s_i32_2), 255i32), host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, l6, host)?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l1, l6, host)?;
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_8d2498732f32(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 128i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(ops::i32_and(l8, 255i32)), 0i64, host)?;
            l10 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, 194i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l15 = s_i32_0;
            l16 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l8, 255i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            'blk_5: {
                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l20 = s_i32_0;
                    l21 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                    ops::i32_store(vm, 0, l22, 4u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    return Ok(l23);
                } else {
                }
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l24, 192i32), 255i32), 128i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l26 = s_i32_0;
                    l27 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store(vm, 0, l28, 4u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    return Ok(l29);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l24, 2i32, host)?;
            l30 = ops::i32_and(ops::i32_and(ops::i32_and(s_i32_0, 15i32), 255i32), 255i32);
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, 8i64, ops::i64_extend_i32_u(l30), host)?;
            l31 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l31, host)?;
            'blk_7: {
                if ops::i64_gt_u(s_i64_0, l2) != 0 {
                    l32 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l33 = s_i32_0;
                    l34 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                    ops::i32_store(vm, 0, l35, 4u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    return Ok(l36);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l24, 3i32), 255i32), 255i32)), host)?;
            l37 = s_i32_0;
            l38 = 2i64;
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l38, l31)) != 0 {
                        break 'blk_8;
                    }
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l38, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l39, 192i32), 255i32), 128i32, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                            l41 = s_i32_0;
                            l42 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store8(vm, 0, l43, 0u32, l40)?;
                            ops::i32_store(vm, 0, l43, 4u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            l44 = l43;
                            return Ok(l44);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l37, 6i32, host)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l39, 63i32), 255i32), 255i32)), host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                    l37 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l38, 1i64, host)?;
                    l38 = s_i64_0;
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            'blk_11: {
                if ops::i32_eq(l30, 0i32) != 0 {
                    s_i32_0 = 36i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, 6i32, l30, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, 32i32, s_i32_1, host)?;
                }
            }
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l37, l46, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l48 = s_i32_0;
                    l49 = l1;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                    ops::i32_store(vm, 0, l50, 4u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    return Ok(l51);
                } else {
                }
            }
            l52 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l37, host)?;
            l53 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l31, host)?;
            l54 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store8(vm, 0, l55, 0u32, l52)?;
            ops::i32_store(vm, 0, l55, 4u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            return Ok(l56);
        } else {
        }
    }
    l57 = 7i64;
    l58 = 2147483648i64;
    l59 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l8, 224i32), 255i32), 192i32, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l57 = 2i64;
            l58 = 128i64;
            l59 = 31i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l8, 240i32), 255i32), 224i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l57 = 3i64;
                    l58 = 2048i64;
                    l59 = 15i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l8, 248i32), 255i32), 240i32, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l57 = 4i64;
                            l58 = 65536i64;
                            l59 = 7i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l8, 252i32), 255i32), 248i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l57 = 5i64;
                                    l58 = 2097152i64;
                                    l59 = 3i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(ops::i32_and(l8, 254i32), 255i32), 252i32, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l57 = 6i64;
                                            l58 = 67108864i64;
                                            l59 = 1i32;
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
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l57, host)?;
    'blk_18: {
        if ops::i64_gt_u(s_i64_0, l2) != 0 {
            l60 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l61 = s_i32_0;
            l62 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store8(vm, 0, l63, 0u32, l60)?;
            ops::i32_store(vm, 0, l63, 4u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        } else {
        }
    }
    l65 = ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l8, l59), 255i32), 255i32));
    l66 = 1i64;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l66, l57)) != 0 {
                break 'blk_19;
            }
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l66, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l67 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, ops::i32_and(ops::i32_and(l67, 192i32), 255i32), 128i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    l68 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l69 = s_i32_0;
                    l70 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l68)?;
                    ops::i32_store(vm, 0, l71, 4u32, l69)?;
                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    return Ok(l72);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 16usize, l65, 6i32, host)?;
            l65 = ops::i64_or(s_i64_0, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l67, 63i32), 255i32), 255i32)));
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l66, 1i64, host)?;
            l66 = s_i64_0;
            continue 'blk_20;
            break 'blk_20;
        }
    }
    'blk_22: {
        if ops::i64_lt_u(l65, l58) != 0 {
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
            l74 = s_i32_0;
            l75 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l73)?;
            ops::i32_store(vm, 0, l76, 4u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            l77 = l76;
            return Ok(l77);
        } else {
        }
    }
    l78 = 1i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l65, 0i64, host)?;
    l79 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, l57, host)?;
    l80 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store8(vm, 0, l81, 0u32, l78)?;
    ops::i32_store(vm, 0, l81, 4u32, l79)?;
    ops::i64_store(vm, 0, l81, 8u32, l80)?;
    l82 = l81;
    return Ok(l82);
    }

    #[inline(never)]
    pub fn f_f951fcb23ee0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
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
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 1usize, l1, 2i32, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, 128i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_extend_i32_u(ops::i32_and(l4, 255i32));
                    l6 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l7 = s_i32_1;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l7, host)?;
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, 240i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, 247i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_add(l3, 4i64);
                    'blk_6: {
                        if ops::i64_gt_u(l8, l1) != 0 {
                            l9 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l10 = s_i32_0;
                            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                            l11 = l10;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l12 = s_i32_0;
                            ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                            ops::i32_store(vm, 0, l12, 4u32, l11)?;
                            l13 = l12;
                            return Ok(l13);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), host)?;
                    l14 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 2i64), host)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 3i64), host)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l14, 192i32), 255i32), 128i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l15, 192i32), 255i32), 128i32, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l16, 192i32), 255i32), 128i32, host)?;
                                }
                            }
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l17 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l18 = s_i32_0;
                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                            l19 = l18;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                            ops::i32_store(vm, 0, l20, 4u32, l19)?;
                            l21 = l20;
                            return Ok(l21);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l4, 7i32), 255i32), 255i32)), 18i32, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l14, 63i32), 255i32), 255i32)), 12i32, host)?;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l15, 63i32), 255i32), 255i32)), 6i32, host)?;
                    l22 = ops::i64_or(s_i64_0, ops::i64_or(s_i64_1, ops::i64_or(s_i64_2, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l16, 63i32), 255i32), 255i32)))));
                    'blk_10: {
                        if ops::i64_lt_u(l22, 65536i64) != 0 {
                            l23 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                            l25 = l24;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store8(vm, 0, l26, 0u32, l23)?;
                            ops::i32_store(vm, 0, l26, 4u32, l25)?;
                            l27 = l26;
                            return Ok(l27);
                        } else {
                        }
                    }
                    l28 = l22;
                    l29 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l30 = s_i32_1;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l30, host)?;
                    l3 = l8;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l4, 248i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l4, 251i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l31 = ops::i64_add(l3, 5i64);
                    'blk_13: {
                        if ops::i64_gt_u(l31, l1) != 0 {
                            l32 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l35 = s_i32_0;
                            ops::i32_store8(vm, 0, l35, 0u32, l32)?;
                            ops::i32_store(vm, 0, l35, 4u32, l34)?;
                            l36 = l35;
                            return Ok(l36);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 2i64), host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 3i64), host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 4i64), host)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l37, 192i32), 255i32), 128i32, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l38, 192i32), 255i32), 128i32, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l39, 192i32), 255i32), 128i32, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, ops::i32_and(ops::i32_and(l40, 192i32), 255i32), 128i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                            l45 = l44;
                            return Ok(l45);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l4, 3i32), 255i32), 255i32)), 24i32, host)?;
                    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l37, 63i32), 255i32), 255i32)), 18i32, host)?;
                    s_i64_2 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l38, 63i32), 255i32), 255i32)), 12i32, host)?;
                    s_i64_3 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 10usize, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l39, 63i32), 255i32), 255i32)), 6i32, host)?;
                    l46 = ops::i64_or(s_i64_0, ops::i64_or(s_i64_1, ops::i64_or(s_i64_2, ops::i64_or(s_i64_3, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(l40, 63i32), 255i32), 255i32))))));
                    'blk_18: {
                        if ops::i64_lt_u(l46, 2097152i64) != 0 {
                            l47 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            l51 = l50;
                            return Ok(l51);
                        } else {
                        }
                    }
                    l52 = l46;
                    l53 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l54 = s_i32_1;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l54, host)?;
                    l3 = l31;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l3, host)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
            'blk_19: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l56 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    l58 = l57;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                    ops::i32_store(vm, 0, l59, 4u32, l58)?;
                    l60 = l59;
                    return Ok(l60);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l55, 8u32)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l61 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l2, host)?;
    l62 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
    l63 = s_i32_0;
    ops::i32_store8(vm, 0, l63, 0u32, l61)?;
    ops::i32_store(vm, 0, l63, 4u32, l62)?;
    l64 = l63;
    return Ok(l64);
    }

    #[inline(never)]
    pub fn f_c92a071e62eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 203i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l1, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l1, 616i32);
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 255i32, host)?;
            l2 = s_i32_0;
            l3 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 16u32, l2)?;
            ops::i32_store(vm, 0, l4, 20u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_3b8d50dbc15a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l0 != 0 {
            let __t0 = l1;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 316i32, host)?;
            l2 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 16u32, l2)?;
            s_i32_0 = l3;
        }
    }
    l4 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
    }

    #[inline(never)]
    pub fn f_3b8d50dbc15a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3b8d50dbc15a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4c16c9740699(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 2i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 270i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_and(s_i32_0, 255i32), host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
            l5 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l5, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_4: {
                        if ops::i32_eq(l5, 271i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_5: {
                                if ops::i64_eq(l3, 0i64) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l4, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_eq(l5, 262i32);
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
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l4, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 271i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_05837f80cfc9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), 5i64, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 260i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 262i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 263i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    l3 = l1;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                l8 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l8, 261i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l8, 255i32);
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 255i32, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l7, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 261i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l2, host)?;
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_da2266d64bd1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 6i32, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 127i32, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 7i32, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l7, 16u32, l3)?;
            ops::i32_store(vm, 0, l7, 20u32, l4)?;
            ops::i32_store(vm, 0, l7, 24u32, l5)?;
            ops::i32_store(vm, 0, l7, 28u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 26i64, host)?;
    l9 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 6i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
    'blk_2: {
        if l1 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 11i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 22i64, host)?;
    l10 = s_i32_0;
    l11 = l2;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, s_i32_1, host)?;
            if ops::i32_eqz(ops::i32_eqz(s_i32_0)) != 0 {
                break 'blk_3;
            }
            s_i64_0 = ops::i64_load(vm, 0, l11, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_and(s_i64_0, 63i64), host)?;
            l12 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, 127i32, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l10, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l11, 6i32, host)?;
            l11 = s_i32_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l13 = ops::i64_extend_i32_u(s_i32_0);
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l13, 0i64)) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l13, 1i64, host)?;
            l13 = s_i64_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l10, l13, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 7i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l9, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l9, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_adfaba4284f9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    let __t0 = 199i32;
    let __t1 = 0i32;
    let __t2 = s_i32_2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_adfaba4284f9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_adfaba4284f9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_aaf21ba5bd8a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_2 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    let __t0 = l0;
    let __t1 = 0i32;
    let __t2 = s_i32_2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_aaf21ba5bd8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_aaf21ba5bd8a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_01311bf54532(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 2i64, host)?;
    s_i64_1 = ops::i64_div_u(s_i64_1, 3i64)?;
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, s_i64_1, 4i64, host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, 10i64, s_i64_1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l2 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 203i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 3i64, host)?;
            if ops::i32_eqz(ops::i64_le_u(s_i64_0, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l5 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
            l6 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l4, 2i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l4, 3i32), 255i32), 4i32, host)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l5, 4i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l5, 15i32), 255i32), 2i32, host)?;
            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l6, 6i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_and(l6, 63i32), 255i32), 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 3i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 12usize, l1, l3, host)?;
    l7 = s_i64_0;
    'blk_3: {
        if ops::i64_eq(l7, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
            l8 = s_i32_0;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l8, 2i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l8, 3i32), 255i32), 4i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
        } else {
            'blk_4: {
                if ops::i64_eq(l7, 2i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                    l9 = s_i32_0;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l3, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                    l10 = s_i32_0;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l9, 2i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l9, 3i32), 255i32), 4i32, host)?;
                    s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l10, 4i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(ops::i32_and(ops::i32_or(s_i32_2, s_i32_3), 255i32), 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l10, 15i32), 255i32), 2i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, 127i32, ops::i32_and(s_i32_2, 255i32), host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 195i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
                } else {
                }
            }
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 204i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l2, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_75975c09d77c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l1, 247i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l1, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l1, 250i32);
                        }
                    }
                }
            }
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_051d0f6d698c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = l1;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l4, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l4, 247i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            s_i32_0 = 251i32;
        }
    }
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l1, 1i64, host)?;
    l6 = s_i64_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l2)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_6: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 2i64, host)?;
                    l6 = s_i64_0;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l7, l5) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                            l8 = s_i64_0;
                            return Ok(l8);
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l6, 1i64, host)?;
                            l6 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l9 = l2;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_ac88be950d0d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_lt_u(l3, l2) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l3, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l4 = l3;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_167630576857(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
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
    'blk_2: {
        if ops::i32_eq(s_i32_0, 255i32) != 0 {
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            'blk_3: {
                if ops::i64_ge_u(s_i64_0, l2) != 0 {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, 0i64, 0i64, host)?;
                    l10 = s_i32_0;
                    l11 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 1i32;
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
                    l14 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 2i64, host)?;
                    l15 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = l16;
                }
            }
        } else {
            l17 = 1i32;
            l18 = l8;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l1, 1i64, host)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l17)?;
            ops::i32_store(vm, 0, l20, 4u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = l20;
        }
    }
    l21 = s_i32_0;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_84d4570a52b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                if ops::i32_eq(l12, 255i32) != 0 {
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
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 2i64, host)?;
                    l10 = s_i64_0;
                } else {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, 1i64, host)?;
                    l10 = s_i64_0;
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l18, 8u32)?;
            'blk_8: {
                if ops::i64_ne(s_i64_0, 0i64) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i64_0 = ops::i64_load(vm, 0, l18, 0u32)?;
                    s_i32_0 = ops::i64_gt_u(s_i64_0, 127i64);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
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
            s_i64_1 = ops::i64_load(vm, 0, l18, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, s_i64_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, s_i32_1, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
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
    }

    #[inline(never)]
    pub fn f_d270031700ca(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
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
                if ops::i32_eq(l21, 255i32) != 0 {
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
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l28, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, s_i32_1, host)?;
                    l19 = ops::i64_add(l19, 2i64);
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l18, l20, host)?;
                    l19 = ops::i64_add(l19, 1i64);
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l36 = 0i32;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 0i64, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    l40 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l41 = s_i32_0;
    ops::i32_store8(vm, 0, l41, 0u32, l36)?;
    ops::i32_store(vm, 0, l41, 4u32, l37)?;
    ops::i32_store(vm, 0, l41, 8u32, l39)?;
    ops::i64_store(vm, 0, l41, 16u32, l40)?;
    l42 = l41;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_2bd2a6484e4c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 4i64, host)?;
    'blk_1: {
        if ops::i64_gt_u(s_i64_0, l2) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l3)?;
            ops::i32_store(vm, 0, l9, 4u32, l4)?;
            ops::i32_store8(vm, 0, l9, 8u32, l5)?;
            ops::i32_store(vm, 0, l9, 12u32, l7)?;
            ops::i64_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 6i32) != 0 {
            l11 = 0i32;
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            l16 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l11)?;
            ops::i32_store(vm, 0, l17, 4u32, l12)?;
            ops::i32_store8(vm, 0, l17, 8u32, l13)?;
            ops::i32_store(vm, 0, l17, 12u32, l15)?;
            ops::i64_store(vm, 0, l17, 16u32, l16)?;
            l18 = l17;
            return Ok(l18);
        } else {
        }
    }
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l19 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = 0i32;
            l21 = 0i32;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            l25 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l20)?;
            ops::i32_store(vm, 0, l26, 4u32, l21)?;
            ops::i32_store8(vm, 0, l26, 8u32, l22)?;
            ops::i32_store(vm, 0, l26, 12u32, l24)?;
            ops::i64_store(vm, 0, l26, 16u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l19, host)?;
    l28 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 2i64, host)?;
    l29 = s_i64_0;
    l30 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l29, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 11i32) != 0 {
            l30 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l29, 1i64, host)?;
            l29 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 22i64, host)?;
    l31 = s_i32_0;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l29, l2)) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l32 = s_i32_0;
            'blk_7: {
                if ops::i32_eq(l32, 7i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                    'blk_8: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l33 = 0i32;
                            l34 = 0i32;
                            l35 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                            l37 = l36;
                            l38 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                            ops::i32_store(vm, 0, l39, 4u32, l34)?;
                            ops::i32_store8(vm, 0, l39, 8u32, l35)?;
                            ops::i32_store(vm, 0, l39, 12u32, l37)?;
                            ops::i64_store(vm, 0, l39, 16u32, l38)?;
                            l40 = l39;
                            return Ok(l40);
                        } else {
                            l41 = 1i32;
                            l42 = l28;
                            l43 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l31, host)?;
                            l44 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l29, 1i64, host)?;
                            l45 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store8(vm, 0, l46, 0u32, l41)?;
                            ops::i32_store(vm, 0, l46, 4u32, l42)?;
                            ops::i32_store8(vm, 0, l46, 8u32, l43)?;
                            ops::i32_store(vm, 0, l46, 12u32, l44)?;
                            ops::i64_store(vm, 0, l46, 16u32, l45)?;
                            l47 = l46;
                            return Ok(l47);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            'blk_9: {
                if ops::i32_lt_u(l32, 127i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_gt_u(l32, 190i32);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    l48 = 0i32;
                    l49 = 0i32;
                    l50 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    l53 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l48)?;
                    ops::i32_store(vm, 0, l54, 4u32, l49)?;
                    ops::i32_store8(vm, 0, l54, 8u32, l50)?;
                    ops::i32_store(vm, 0, l54, 12u32, l52)?;
                    ops::i64_store(vm, 0, l54, 16u32, l53)?;
                    l55 = l54;
                    return Ok(l55);
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l32, 127i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l31, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l29, 1i64, host)?;
            l29 = s_i64_0;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l56 = 0i32;
    l57 = 0i32;
    l58 = 0i32;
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
    ops::i32_store8(vm, 0, l62, 0u32, l56)?;
    ops::i32_store(vm, 0, l62, 4u32, l57)?;
    ops::i32_store8(vm, 0, l62, 8u32, l58)?;
    ops::i32_store(vm, 0, l62, 12u32, l60)?;
    ops::i64_store(vm, 0, l62, 16u32, l61)?;
    l63 = l62;
    return Ok(l63);
    }

    #[inline(never)]
    pub fn f_353248f84b3c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, -1i64, 288230376151711743i64, host)?;
    l1 = s_i32_0;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 1i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l2, host)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l8 = 0i32;
                        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        return Ok(l11);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, 6i32, host)?;
                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(ops::i32_and(l7, 255i32)), host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                l2 = s_i32_0;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 1i32;
    l13 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l14 = s_i32_0;
    ops::i32_store8(vm, 0, l14, 0u32, l12)?;
    ops::i32_store(vm, 0, l14, 4u32, l13)?;
    l15 = l14;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_f05c740771f1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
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
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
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
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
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
            s_i32_0 = ops::i32_ne(s_i32_0, 203i32);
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
    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l1, 1i64, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            'blk_4: {
                if ops::i32_ne(s_i32_0, 199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 8u32)?;
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            l13 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l10)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            s_i32_0 = ops::i64_ne(s_i64_0, 0i64);
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l17)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
    l23 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, l23, host)?;
    l24 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
    l25 = s_i64_0;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l25, l2)) != 0 {
                break 'blk_8;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l25, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            'blk_10: {
                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    'blk_11: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), l23) != 0 {
                            l26 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l24, host)?;
                            l27 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 1i64, host)?;
                            l28 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l29 = s_i32_0;
                            ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                            ops::i32_store(vm, 0, l29, 4u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            l30 = l29;
                            return Ok(l30);
                        } else {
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
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 4i64, host)?;
            'blk_12: {
                if ops::i64_gt_u(s_i64_0, l2) != 0 {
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
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l25, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l43 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 1i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l44 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 2i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l45 = s_i32_0;
            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 3i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l46 = s_i32_0;
            'blk_13: {
                if ops::i32_lt_u(l43, 127i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_14: {
                        if ops::i32_gt_u(l43, 190i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_15: {
                                if ops::i32_lt_u(l44, 127i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_gt_u(l44, 190i32);
                                }
                            }
                        }
                    }
                }
            }
            'blk_16: {
                if s_i32_0 != 0 {
                    l47 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    l50 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l47)?;
                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l43, 127i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l44, 127i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l54 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l53, 2i32, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l54, 4i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l24, ops::i32_and(ops::i32_or(s_i32_1, s_i32_2), 255i32), host)?;
            'blk_17: {
                if ops::i32_eq(l45, 195i32) != 0 {
                    'blk_18: {
                        if ops::i32_ne(l46, 195i32) != 0 {
                            l55 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            l58 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store8(vm, 0, l59, 0u32, l55)?;
                            ops::i32_store(vm, 0, l59, 4u32, l57)?;
                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                            l60 = l59;
                            return Ok(l60);
                        } else {
                        }
                    }
                } else {
                    'blk_19: {
                        if ops::i32_lt_u(l45, 127i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_gt_u(l45, 190i32);
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l61 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            l63 = l62;
                            l64 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store8(vm, 0, l65, 0u32, l61)?;
                            ops::i32_store(vm, 0, l65, 4u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            return Ok(l66);
                        } else {
                        }
                    }
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l45, 127i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                    l67 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l54, 15i32), 255i32), 4i32, host)?;
                    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l67, 2i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l24, ops::i32_and(ops::i32_or(s_i32_1, s_i32_2), 255i32), host)?;
                    'blk_21: {
                        if ops::i32_ne(l46, 195i32) != 0 {
                            'blk_22: {
                                if ops::i32_lt_u(l46, 127i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_gt_u(l46, 190i32);
                                }
                            }
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    l68 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                                    l70 = l69;
                                    l71 = l1;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store8(vm, 0, l72, 0u32, l68)?;
                                    ops::i32_store(vm, 0, l72, 4u32, l70)?;
                                    ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                    l73 = l72;
                                    return Ok(l73);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l46, 127i32, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                            l74 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, ops::i32_and(ops::i32_and(l67, 3i32), 255i32), 6i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l24, ops::i32_and(ops::i32_or(s_i32_1, l74), 255i32), host)?;
                        } else {
                        }
                    }
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l25, 4i64, host)?;
            l25 = s_i64_0;
            vm.deduct_1(host)?;
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l75 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    l78 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l79 = s_i32_0;
    ops::i32_store8(vm, 0, l79, 0u32, l75)?;
    ops::i32_store(vm, 0, l79, 4u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    l80 = l79;
    return Ok(l80);
    }

    #[inline(never)]
    pub fn f_1b7aa7a0cf1a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 128i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 1i64;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 194i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 0i64;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 224i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l6 = 2i64;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 240i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l7 = 3i64;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 248i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l8 = 4i64;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 252i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l9 = 5i64;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 254i32, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l10 = 6i64;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, 254i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l11 = 7i64;
            return Ok(l11);
        } else {
        }
    }
    l12 = ops::i64_add(l1, 1i64);
    'blk_9: {
        if ops::i64_ge_u(l12, l2) != 0 {
            l13 = 0i64;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_and(l14, 192i32), 255i32), 128i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l15 = 0i64;
            return Ok(l15);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, 2i32, host)?;
    l16 = ops::i64_add(8i64, ops::i64_extend_i32_u(ops::i32_and(ops::i32_and(ops::i32_and(s_i32_1, 15i32), 255i32), 255i32)));
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_43a93d340228(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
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
    pub fn f_91724bba92b0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l1 = ops::i64_lt_s(s_i64_0, 0i64);
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_edef68562519(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    'blk_1: {
        if ops::i64_lt_s(l0, 0i64) != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l2 = s_i64_0;
    l3 = l1;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_14fe1ffed8a9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = ops::i64_extend_i32_s(l0);
    return dispatch.tail_step_p_i64_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_14fe1ffed8a9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_14fe1ffed8a9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8784b6b05afe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_1: {
        if ops::i64_ge_s(s_i64_0, 0i64) != 0 {
            l1 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            l2 = s_i32_0;
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_3de003086be6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_ad3879a41b90(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    'blk_1: {
        if ops::i64_lt_s(l1, 0i64) != 0 {
            s_i64_0 = -1i64;
        } else {
            s_i64_0 = 0i64;
        }
    }
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    'blk_2: {
        if ops::i64_eq(s_i64_0, l2) != 0 {
            l3 = 1i32;
            l4 = l1;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i64_store(vm, 0, l6, 8u32, l4)?;
            ops::i32_store8(vm, 0, l6, 16u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            l8 = 0i64;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i64_store(vm, 0, l10, 8u32, l8)?;
            ops::i32_store8(vm, 0, l10, 16u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_ba147d615bd8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l7 = s_i64_0;
    'blk_2: {
        if ops::i64_ge_s(l7, -2147483648i64) != 0 {
            s_i32_0 = ops::i64_le_s(l7, 2147483647i64);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l7, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store8(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        } else {
            l12 = 0i32;
            l13 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store8(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_a7e73fa05f05(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l3 = s_i64_0;
    'blk_1: {
        if ops::i64_ne(l2, l3) != 0 {
            s_i32_0 = ops::i64_lt_s(l2, l3);
        } else {
            s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
            s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
            s_i32_0 = ops::i64_lt_u(s_i64_0, s_i64_1);
        }
    }
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_950fab1a0328_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_950fab1a0328(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_950fab1a0328_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a2c3b6626074_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    let __t0 = s_i32_0;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a2c3b6626074(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a2c3b6626074_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5320bd22e8c8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            let __t0 = s_i32_0;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
        } else {
            let __t2 = l0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_5320bd22e8c8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_5320bd22e8c8_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5d1809e7ac76(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l2 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l1)?;
            ops::i32_store(vm, 0, l4, 4u32, l2)?;
            ops::i32_store8(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = l4;
        } else {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_5c06f1814f81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l5 = s_i64_0;
    l6 = ops::i64_ge_s(ops::i64_and(ops::i64_xor(l3, l4), ops::i64_xor(l3, l5)), 0i64);
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_8ba6a77ef47c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l2, 8u32)?;
    l3 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l4 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l1, 8u32)?;
    l5 = s_i64_0;
    l6 = ops::i64_ge_s(ops::i64_and(ops::i64_xor(l4, l5), ops::i64_xor(l3, l4)), 0i64);
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_4800249c5b94_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l3, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, 0i64, i64::MIN, host)?;
            let __t0 = l6;
            let __t1 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t0, __t1);
        } else {
            s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, -1i64, 9223372036854775807i64, host)?;
            let __t2 = l6;
            let __t3 = s_i32_1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 7usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_4800249c5b94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4800249c5b94_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5b9a8ea9dc49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_4f67b78c75ce(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
        } else {
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    l15 = 1i32;
    l16 = l14;
    l17 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
    ops::i32_store(vm, 0, l18, 4u32, l16)?;
    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_59e94571c701(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l8 = s_i32_0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
        } else {
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    l15 = 1i32;
    l16 = l14;
    l17 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l15)?;
    ops::i32_store(vm, 0, l18, 4u32, l16)?;
    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_7b2c35be9d49(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l2;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = 1i32;
            l6 = l4;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, l1, host)?;
                    l10 = s_i32_0;
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l10)?;
                    ops::i32_store8(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l1, host)?;
                    l14 = s_i32_0;
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l14)?;
                    ops::i32_store8(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = l16;
                }
            }
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_74a9fa2bfe0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l7)?;
            ops::i32_store8(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_4fbf59feb15f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_ge_u(l1, 128i32) != 0 {
            l2 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l1, 0i32) != 0 {
            l7 = 1i32;
            l8 = l0;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l12 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l13 = s_i64_0;
    l14 = l13;
    'blk_3: {
        if ops::i32_lt_u(l1, 64i32) != 0 {
            l15 = 1i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l12, l1, host)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, 64i32, l1, host)?;
            s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 4usize, l13, s_i32_2, host)?;
            l16 = ops::i64_or(s_i64_0, s_i64_1);
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l14, l1, host)?;
            l17 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l21 = s_i32_0;
            ops::i32_store8(vm, 0, l21, 0u32, l15)?;
            ops::i32_store(vm, 0, l21, 4u32, l19)?;
            ops::i32_store8(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = l21;
        } else {
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l14, 63i32, host)?;
            l22 = s_i64_0;
            'blk_4: {
                if ops::i32_eq(l1, 64i32) != 0 {
                    l23 = 1i32;
                    l24 = l13;
                    l25 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l23)?;
                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                    ops::i32_store8(vm, 0, l29, 8u32, l28)?;
                    s_i32_0 = l29;
                } else {
                    l30 = 1i32;
                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 64i32, host)?;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 5usize, l14, s_i32_1, host)?;
                    l31 = s_i64_0;
                    l32 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    l35 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l30)?;
                    ops::i32_store(vm, 0, l36, 4u32, l34)?;
                    ops::i32_store8(vm, 0, l36, 8u32, l35)?;
                    s_i32_0 = l36;
                }
            }
        }
    }
    l37 = s_i32_0;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_acad7bf04e18_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_acad7bf04e18(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_acad7bf04e18_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5065397f1541(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    l1 = ops::i32_eqz(s_i32_0);
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_3739361f4d86(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_dd26bdb27e07(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_8450c6613461(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if ops::i64_gt_u(l1, 0i64) != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 0i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 1usize, l1, 1i64, host)?;
            l1 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_eq(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = l0;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, 0i64, l1, host)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_2e4d9f5b106a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            l3 = l0;
            l4 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_d665406e3926(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l1 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_1cb2594471c2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l0, 4294967295i64), host)?;
            l1 = s_i32_0;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l0, 32i32, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
            l2 = s_i32_0;
            'blk_2: {
                if ops::i32_eq(l2, 0i32) != 0 {
                    l3 = 0i32;
                    l4 = l1;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l5 = s_i32_0;
                    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
                    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l5, 16u32, l4)?;
                    l6 = l5;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store8(vm, 0, l7, 0u32, l3)?;
                    ops::i32_store(vm, 0, l7, 4u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    l8 = 0i32;
                    l9 = l1;
                    l10 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l11, 16u32, l9)?;
                    ops::i32_store(vm, 0, l11, 20u32, l10)?;
                    l12 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l8)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    s_i32_0 = l13;
                }
            }
        }
    }
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_bb49ba0df57a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_1: {
        if ops::i32_eq(l0, 0i32) != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        } else {
            l1 = 0i32;
            l2 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 16u32, l2)?;
            l4 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l1)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        }
    }
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_b1cc4b656df8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = ops::i32_and(l0, 255i32);
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_b1cc4b656df8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b1cc4b656df8_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2a9df8b3e2ab_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    l1 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    l2 = s_i64_0;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l1, 4294967295i64), host)?;
    l3 = s_i32_1;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l1, 32i32, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_1, host)?;
    l4 = s_i32_1;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_and(l2, 4294967295i64), host)?;
    l5 = s_i32_1;
    s_i64_1 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 2usize, l2, 32i32, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_1, host)?;
    l6 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l3)?;
    ops::i32_store(vm, 0, l7, 20u32, l4)?;
    ops::i32_store(vm, 0, l7, 24u32, l5)?;
    ops::i32_store(vm, 0, l7, 28u32, l6)?;
    let __t0 = 0i32;
    let __t1 = l7;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_2a9df8b3e2ab(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2a9df8b3e2ab_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dd89ddbedf64_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    let __t0 = s_i32_0;
    let __t1 = s_i32_1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_dd89ddbedf64(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_dd89ddbedf64_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
