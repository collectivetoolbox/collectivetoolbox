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

//! Generated native Rust WebAssembly substitute chunk `85899_84192_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_b3ffe5ce6c8f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_8a167f8d9f8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 19i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l5 = s_i32_0;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l8, 16u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l8, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 19u32, 101i32)?;
            l9 = l8;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l9)?;
            ops::i32_store8(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l12)?;
            ops::i32_store(vm, 0, l14, 12u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l16, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l16, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l16, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l16, 19u32, 101i32)?;
            l17 = l16;
            l18 = 1i32;
            l19 = l7;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l17)?;
            ops::i32_store8(vm, 0, l21, 4u32, l18)?;
            ops::i32_store(vm, 0, l21, 8u32, l19)?;
            ops::i32_store(vm, 0, l21, 12u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l15)?;
            ops::i32_store(vm, 0, l23, 20u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    l25 = l2;
    l26 = 20i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l26, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l27 = s_i32_0;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l27, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            l30 = s_i32_0;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l31, host)?;
            l32 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l33, 16u32, 111i32)?;
            ops::i32_store8(vm, 0, l33, 17u32, 107i32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l32, host)?;
            l35 = s_i32_0;
            l36 = l29;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l34)?;
            ops::i32_store8(vm, 0, l38, 4u32, l35)?;
            ops::i32_store(vm, 0, l38, 8u32, l36)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l40, 16u32, 101i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l40, 17u32, 114i32)?;
            ops::i32_store8(vm, 0, l40, 18u32, 114i32)?;
            l41 = l40;
            l42 = 1i32;
            l43 = 15i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l43, host)?;
            l44 = s_i32_0;
            'blk_3: {
                if l32 != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l41)?;
            ops::i32_store8(vm, 0, l46, 4u32, l42)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 16u32, l39)?;
            ops::i32_store(vm, 0, l48, 20u32, l47)?;
            l49 = l48;
            return Ok(l49);
        } else {
        }
    }
    l50 = l2;
    l51 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l50, l51, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 8606216600190023279i64)?;
            l53 = l52;
            l54 = 0i32;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l55, host)?;
            l56 = s_i32_0;
            l57 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, l53)?;
            ops::i32_store8(vm, 0, l58, 4u32, l54)?;
            ops::i32_store(vm, 0, l58, 8u32, l56)?;
            ops::i32_store(vm, 0, l58, 12u32, l57)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l60, 16u32, 7957695010998479204i64)?;
            ops::i32_store8(vm, 0, l60, 24u32, 66i32)?;
            ops::i32_store8(vm, 0, l60, 25u32, 121i32)?;
            ops::i32_store8(vm, 0, l60, 26u32, 90i32)?;
            ops::i32_store8(vm, 0, l60, 27u32, 101i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l60, 28u32, 114i32)?;
            ops::i32_store8(vm, 0, l60, 29u32, 111i32)?;
            l61 = l60;
            l62 = 0i32;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l63, host)?;
            l64 = s_i32_0;
            l65 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, l61)?;
            ops::i32_store8(vm, 0, l66, 4u32, l62)?;
            ops::i32_store(vm, 0, l66, 8u32, l64)?;
            ops::i32_store(vm, 0, l66, 12u32, l65)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l68, 16u32, 8462055232039581039i64)?;
            ops::i32_store8(vm, 0, l68, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l68, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l68, 26u32, 115i32)?;
            l69 = l68;
            l70 = 0i32;
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l71, host)?;
            l72 = s_i32_0;
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l69)?;
            ops::i32_store8(vm, 0, l74, 4u32, l70)?;
            ops::i32_store(vm, 0, l74, 8u32, l72)?;
            ops::i32_store(vm, 0, l74, 12u32, l73)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l76, 16u32, 8449437233025348198i64)?;
            ops::i32_store8(vm, 0, l76, 24u32, 102i32)?;
            ops::i32_store8(vm, 0, l76, 25u32, 102i32)?;
            ops::i32_store8(vm, 0, l76, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l76, 27u32, 114i32)?;
            l77 = l76;
            l78 = 0i32;
            l79 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l79, host)?;
            l80 = s_i32_0;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l77)?;
            ops::i32_store8(vm, 0, l82, 4u32, l78)?;
            ops::i32_store(vm, 0, l82, 8u32, l80)?;
            ops::i32_store(vm, 0, l82, 12u32, l81)?;
            l83 = l82;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l84, 16u32, 5000237400500629097i64)?;
            ops::i32_store8(vm, 0, l84, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l84, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l84, 26u32, 111i32)?;
            ops::i32_store8(vm, 0, l84, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l84, 28u32, 105i32)?;
            ops::i32_store8(vm, 0, l84, 29u32, 110i32)?;
            ops::i32_store8(vm, 0, l84, 30u32, 103i32)?;
            l85 = l84;
            l86 = 0i32;
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l87, host)?;
            l88 = s_i32_0;
            l89 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, l85)?;
            ops::i32_store8(vm, 0, l90, 4u32, l86)?;
            ops::i32_store(vm, 0, l90, 8u32, l88)?;
            ops::i32_store(vm, 0, l90, 12u32, l89)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 5936663936071463796i64)?;
            ops::i32_store8(vm, 0, l92, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l92, 33u32, 110i32)?;
            ops::i32_store8(vm, 0, l92, 34u32, 103i32)?;
            ops::i32_store8(vm, 0, l92, 35u32, 101i32)?;
            l93 = l92;
            vm.deduct_1(host)?;
            l94 = 0i32;
            l95 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l95, host)?;
            l96 = s_i32_0;
            l97 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l93)?;
            ops::i32_store8(vm, 0, l98, 4u32, l94)?;
            ops::i32_store(vm, 0, l98, 8u32, l96)?;
            ops::i32_store(vm, 0, l98, 12u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            ops::i32_store(vm, 0, l100, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l100, 16u32, 7593427848265884016i64)?;
            ops::i32_store8(vm, 0, l100, 24u32, 108i32)?;
            ops::i32_store8(vm, 0, l100, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l100, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l100, 27u32, 101i32)?;
            l101 = l100;
            l102 = 0i32;
            l103 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l103, host)?;
            l104 = s_i32_0;
            l105 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l101)?;
            ops::i32_store8(vm, 0, l106, 4u32, l102)?;
            ops::i32_store(vm, 0, l106, 8u32, l104)?;
            ops::i32_store(vm, 0, l106, 12u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l108, 16u32, 8386658464824651381i64)?;
            ops::i32_store8(vm, 0, l108, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l108, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l108, 26u32, 78i32)?;
            ops::i32_store8(vm, 0, l108, 27u32, 111i32)?;
            ops::i32_store8(vm, 0, l108, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l108, 29u32, 101i32)?;
            l109 = l108;
            l110 = 0i32;
            l111 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l111, host)?;
            l112 = s_i32_0;
            l113 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, l109)?;
            ops::i32_store8(vm, 0, l114, 4u32, l110)?;
            ops::i32_store(vm, 0, l114, 8u32, l112)?;
            ops::i32_store(vm, 0, l114, 12u32, l113)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l116, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l116, 24u32, 8027758030729343860i64)?;
            ops::i64_store(vm, 0, l116, 32u32, 7453001439825392754i64)?;
            ops::i32_store8(vm, 0, l116, 40u32, 101i32)?;
            l117 = l116;
            l118 = 0i32;
            l119 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l119, host)?;
            l120 = s_i32_0;
            l121 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l122 = s_i32_0;
            ops::i32_store(vm, 0, l122, 0u32, l117)?;
            ops::i32_store8(vm, 0, l122, 4u32, l118)?;
            ops::i32_store(vm, 0, l122, 8u32, l120)?;
            ops::i32_store(vm, 0, l122, 12u32, l121)?;
            l123 = l122;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l124 = s_i32_0;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l124, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l124, 24u32, 8245886844028941172i64)?;
            ops::i64_store(vm, 0, l124, 32u32, 7306930284706161005i64)?;
            l125 = l124;
            l126 = 0i32;
            l127 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l127, host)?;
            l128 = s_i32_0;
            l129 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, l125)?;
            ops::i32_store8(vm, 0, l130, 4u32, l126)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l130, 8u32, l128)?;
            ops::i32_store(vm, 0, l130, 12u32, l129)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l132, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l132, 24u32, 7597103515385295732i64)?;
            ops::i64_store(vm, 0, l132, 32u32, 7453001439861043043i64)?;
            ops::i32_store8(vm, 0, l132, 40u32, 101i32)?;
            l133 = l132;
            l134 = 0i32;
            l135 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l135, host)?;
            l136 = s_i32_0;
            l137 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, l133)?;
            ops::i32_store8(vm, 0, l138, 4u32, l134)?;
            ops::i32_store(vm, 0, l138, 8u32, l136)?;
            ops::i32_store(vm, 0, l138, 12u32, l137)?;
            l139 = l138;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 60i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l140, 16u32, l59)?;
            ops::i32_store(vm, 0, l140, 20u32, l67)?;
            ops::i32_store(vm, 0, l140, 24u32, l75)?;
            ops::i32_store(vm, 0, l140, 28u32, l83)?;
            ops::i32_store(vm, 0, l140, 32u32, l91)?;
            ops::i32_store(vm, 0, l140, 36u32, l99)?;
            ops::i32_store(vm, 0, l140, 40u32, l107)?;
            ops::i32_store(vm, 0, l140, 44u32, l115)?;
            ops::i32_store(vm, 0, l140, 48u32, l123)?;
            ops::i32_store(vm, 0, l140, 52u32, l131)?;
            ops::i32_store(vm, 0, l140, 56u32, l139)?;
            l141 = l140;
            return Ok(l141);
        } else {
        }
    }
    l142 = l2;
    l143 = 24i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l142, l143, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            l144 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, s_i32_0, host)?;
            l145 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l144, l145, host)?;
            l146 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l146, 16u32)?;
            l147 = s_i32_0;
            return Ok(l147);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_94f39cbba021(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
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
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    l5 = 19i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l6 = l3;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l8 = l0;
                    l9 = 2532i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l9, host)?;
                } else {
                }
            }
            l10 = l0;
            l11 = 2547i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l10, l11, host)?;
            l12 = l0;
            l13 = l2;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l12, l13, host)?;
            l14 = l0;
            l15 = 0i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l14, l15, host)?;
            return Ok(());
        } else {
        }
    }
    l16 = l1;
    l17 = 20i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = l3;
            l19 = 1i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l20 = l0;
                    l21 = 2532i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l20, l21, host)?;
                } else {
                }
            }
            l22 = l0;
            l23 = 2547i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l22, l23, host)?;
            l24 = l0;
            l25 = l2;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l24, l25, host)?;
            l26 = l0;
            l27 = 0i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l26, l27, host)?;
            return Ok(());
        } else {
        }
    }
    l28 = l1;
    l29 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l28, l29, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l30 = l0;
            l31 = 2535i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l30, l31, host)?;
            l32 = l0;
            l33 = l2;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l32, l33, host)?;
            l34 = l0;
            l35 = 203i32;
            l36 = l3;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l34, l35, l36, host)?;
            return Ok(());
        } else {
        }
    }
    l37 = l1;
    l38 = 24i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l37, l38, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l39 = l0;
            l40 = 2535i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l39, l40, host)?;
            l41 = l0;
            l42 = 2547i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l41, l42, host)?;
            l43 = l0;
            l44 = l2;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l43, l44, host)?;
            l45 = l0;
            l46 = 0i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 5usize, l45, l46, host)?;
            l47 = l0;
            l48 = 207i32;
            l49 = l3;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l47, l48, l49, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

}
