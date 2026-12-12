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

//! Generated native Rust WebAssembly substitute chunk `85899_88792_2`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_74bd4d312fe0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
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
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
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
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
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
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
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
    let mut l316: i32 = 0i32;
    let mut l317: i64 = 0i64;
    let mut l318: i32 = 0i32;
    let mut l319: i64 = 0i64;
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
    let mut l339: i64 = 0i64;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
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
    let mut l365: i64 = 0i64;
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
    let mut l386: i64 = 0i64;
    let mut l387: i32 = 0i32;
    let mut l388: i64 = 0i64;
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
    let mut l401: i64 = 0i64;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i64 = 0i64;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i64 = 0i64;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i64 = 0i64;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i64 = 0i64;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i64 = 0i64;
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
    let mut l452: i64 = 0i64;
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
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i64 = 0i64;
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
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l8 = s_i32_0;
    l9 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l9, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 24u32)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l12 = 0i64;
                    'blk_4: {
                        'blk_5: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l12, l9)) != 0 {
                                break 'blk_4;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l12, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 24u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l13, 32u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l10, 32u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                                    s_i32_0 = ops::i32_eqz(s_i32_0);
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
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l12, 1i64, host)?;
                            l12 = s_i64_0;
                            continue 'blk_5;
                            break 'blk_5;
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 44u32)?;
                            l14 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l16 = s_i32_0;
                            l17 = 0i32;
                            'blk_11: {
                                'blk_12: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l17, l16) != 0 {
                                        break 'blk_11;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
                                    l18 = s_i32_0;
                                    'blk_13: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
                                        'blk_14: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l17 = ops::i32_add(l17, 1i32);
                                    continue 'blk_12;
                                    break 'blk_12;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 48u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                            l21 = s_i32_0;
                            l22 = 0i32;
                            'blk_15: {
                                'blk_16: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l22, l21) != 0 {
                                        break 'blk_15;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
                                    l23 = s_i32_0;
                                    'blk_17: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l22 = ops::i32_add(l22, 1i32);
                                    continue 'blk_16;
                                    break 'blk_16;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 52u32)?;
                            l24 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                            l26 = s_i32_0;
                            l27 = 0i32;
                            'blk_19: {
                                'blk_20: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l27, l26) != 0 {
                                        break 'blk_19;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
                                    l28 = s_i32_0;
                                    'blk_21: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l27 = ops::i32_add(l27, 1i32);
                                    continue 'blk_20;
                                    break 'blk_20;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 56u32)?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                            l30 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                            l31 = s_i32_0;
                            l32 = 0i32;
                            'blk_23: {
                                'blk_24: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l32, l31) != 0 {
                                        break 'blk_23;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                                    l33 = s_i32_0;
                                    'blk_25: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                                        'blk_26: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l32 = ops::i32_add(l32, 1i32);
                                    continue 'blk_24;
                                    break 'blk_24;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l10, 60u32)?;
                            l34 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            l35 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                            l36 = s_i32_0;
                            l37 = 0i32;
                            'blk_27: {
                                'blk_28: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l37, l36) != 0 {
                                        break 'blk_27;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                                    l38 = s_i32_0;
                                    'blk_29: {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                                        'blk_30: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                    }
                                    l37 = ops::i32_add(l37, 1i32);
                                    continue 'blk_28;
                                    break 'blk_28;
                                }
                            }
                        } else {
                        }
                    }
                }
            }
            s_i32_1 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 28u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l3, s_i32_1, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 32u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l41 = s_i32_0;
            l42 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l42, l41) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l40, ops::i32_mul(l42, 4i32)), 0u32)?;
                    l43 = s_i32_0;
                    'blk_33: {
                        l44 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                        l45 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                        l46 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
                        l47 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l48 = s_i32_1;
                        ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                        ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                        l49 = l48;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l50 = s_i32_1;
                        ops::i32_store(vm, 0, l50, 0u32, l44)?;
                        ops::i32_store8(vm, 0, l50, 4u32, l45)?;
                        ops::i32_store(vm, 0, l50, 8u32, l46)?;
                        ops::i32_store(vm, 0, l50, 12u32, l47)?;
                        ops::i32_store(vm, 0, l50, 16u32, l49)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l5, l50, host)?;
                    }
                    l42 = ops::i32_add(l42, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 44u32)?;
            l51 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l53 = s_i32_0;
            l54 = 0i32;
            'blk_34: {
                'blk_35: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l54, l53) != 0 {
                        break 'blk_34;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l52, ops::i32_mul(l54, 4i32)), 0u32)?;
                    l55 = s_i32_0;
                    'blk_36: {
                        l56 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
                        l57 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l55, 4u32)?;
                        l58 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l55, 8u32)?;
                        l59 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l60 = s_i32_1;
                        ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                        ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                        l61 = l60;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l62 = s_i32_1;
                        ops::i32_store(vm, 0, l62, 0u32, l56)?;
                        ops::i32_store8(vm, 0, l62, 4u32, l57)?;
                        ops::i32_store(vm, 0, l62, 8u32, l58)?;
                        ops::i32_store(vm, 0, l62, 12u32, l59)?;
                        ops::i32_store(vm, 0, l62, 16u32, l61)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l6, l62, host)?;
                    }
                    l54 = ops::i32_add(l54, 1i32);
                    continue 'blk_35;
                    break 'blk_35;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 48u32)?;
            l63 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 0u32)?;
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
            l65 = s_i32_0;
            l66 = 0i32;
            'blk_37: {
                'blk_38: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l66, l65) != 0 {
                        break 'blk_37;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l64, ops::i32_mul(l66, 4i32)), 0u32)?;
                    l67 = s_i32_0;
                    'blk_39: {
                        l68 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
                        l69 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l67, 1u32)?;
                        l70 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l67, 4u32)?;
                        l71 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l67, 8u32)?;
                        l72 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 0i32, host)?;
                        l73 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l74 = s_i32_1;
                        ops::i32_store(vm, 0, l74, 0u32, l68)?;
                        ops::i32_store8(vm, 0, l74, 4u32, l69)?;
                        ops::i32_store8(vm, 0, l74, 5u32, l70)?;
                        ops::i32_store(vm, 0, l74, 8u32, l71)?;
                        ops::i32_store(vm, 0, l74, 12u32, l72)?;
                        ops::i32_store(vm, 0, l74, 16u32, l73)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, l74, host)?;
                    }
                    l66 = ops::i32_add(l66, 1i32);
                    continue 'blk_38;
                    break 'blk_38;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l10, 52u32)?;
            l75 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
            l76 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
            l77 = s_i32_0;
            l78 = 0i32;
            'blk_40: {
                'blk_41: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l78, l77) != 0 {
                        break 'blk_40;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l76, ops::i32_mul(l78, 4i32)), 0u32)?;
                    l79 = s_i32_0;
                    'blk_42: {
                        l80 = l11;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                        l81 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l79, 4u32)?;
                        l82 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l79, 8u32)?;
                        l83 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l84 = s_i32_1;
                        ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                        ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                        l85 = l84;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                        l86 = s_i32_1;
                        ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                        ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                        l87 = l86;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
                        l88 = s_i32_1;
                        ops::i32_store(vm, 0, l88, 0u32, l80)?;
                        ops::i32_store8(vm, 0, l88, 4u32, l81)?;
                        ops::i32_store(vm, 0, l88, 8u32, l82)?;
                        ops::i32_store(vm, 0, l88, 12u32, l83)?;
                        ops::i32_store(vm, 0, l88, 16u32, l85)?;
                        ops::i32_store(vm, 0, l88, 20u32, l87)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l8, l88, host)?;
                    }
                    l78 = ops::i32_add(l78, 1i32);
                    continue 'blk_41;
                    break 'blk_41;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
    l89 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l90 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l4, host)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l5, host)?;
    l92 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l6, host)?;
    l93 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l7, host)?;
    l94 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l8, host)?;
    l95 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l96 = s_i32_0;
    l9 = 0i64;
    'blk_43: {
        'blk_44: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_43;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l97 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l97, 36u32)?;
            l99 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            l101 = s_i32_0;
            l102 = 0i32;
            'blk_45: {
                'blk_46: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l102, l101) != 0 {
                        break 'blk_45;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l100, ops::i32_mul(l102, 4i32)), 0u32)?;
                    l103 = s_i32_0;
                    'blk_47: {
                        s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                        l104 = s_i32_0;
                        l105 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l103, 8u32)?;
                        l106 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l103, 12u32)?;
                        l107 = s_i32_0;
                        l108 = 0i64;
                        'blk_48: {
                            'blk_49: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_eqz(ops::i64_lt_u(l108, l9)) != 0 {
                                    break 'blk_48;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l108, host)?;
                                l109 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l109, 24u32)?;
                                'blk_50: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l109, 32u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l104, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_51: {
                                    if s_i32_0 != 0 {
                                        l105 = 1i32;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l108, host)?;
                                        l110 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l106, 0u32)?;
                                        'blk_52: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                                                'blk_53: {
                                                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
                                                        l111 = s_i32_0;
                                                        l112 = 0i64;
                                                        'blk_54: {
                                                            'blk_55: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l92, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_54;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l92, l112, host)?;
                                                                l113 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l113, 8u32)?;
                                                                l114 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
                                                                'blk_56: {
                                                                    if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l113, 4u32)?;
                                                                        'blk_57: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l114, 0u32)?;
                                                                                'blk_58: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l114, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l111, host)?;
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
                                                                'blk_59: {
                                                                    if s_i32_0 != 0 {
                                                                        l115 = l107;
                                                                        l116 = 0i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l112, host)?;
                                                                        l117 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l118 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l118, 0u32, l115)?;
                                                                        ops::i32_store8(vm, 0, l118, 4u32, l116)?;
                                                                        ops::i32_store(vm, 0, l118, 8u32, l117)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l118, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l112, 1i64, host)?;
                                                                l112 = s_i64_0;
                                                                continue 'blk_55;
                                                                break 'blk_55;
                                                            }
                                                        }
                                                        l112 = 0i64;
                                                        'blk_60: {
                                                            'blk_61: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l93, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_60;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l93, l112, host)?;
                                                                l119 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l119, 8u32)?;
                                                                l120 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                                                                'blk_62: {
                                                                    if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l119, 4u32)?;
                                                                        'blk_63: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l120, 0u32)?;
                                                                                'blk_64: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l111, host)?;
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
                                                                'blk_65: {
                                                                    if s_i32_0 != 0 {
                                                                        l121 = l107;
                                                                        l122 = 1i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l112, host)?;
                                                                        l123 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l124 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l124, 0u32, l121)?;
                                                                        ops::i32_store8(vm, 0, l124, 4u32, l122)?;
                                                                        ops::i32_store(vm, 0, l124, 8u32, l123)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l124, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l112, 1i64, host)?;
                                                                l112 = s_i64_0;
                                                                continue 'blk_61;
                                                                break 'blk_61;
                                                            }
                                                        }
                                                        l112 = 0i64;
                                                        'blk_66: {
                                                            'blk_67: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l94, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_66;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l94, l112, host)?;
                                                                l125 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l125, 8u32)?;
                                                                l126 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                                                                'blk_68: {
                                                                    if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l125, 4u32)?;
                                                                        'blk_69: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                                                                                'blk_70: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l111, host)?;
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
                                                                'blk_71: {
                                                                    if s_i32_0 != 0 {
                                                                        l127 = l107;
                                                                        l128 = 2i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l112, host)?;
                                                                        l129 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l130 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l130, 0u32, l127)?;
                                                                        ops::i32_store8(vm, 0, l130, 4u32, l128)?;
                                                                        ops::i32_store(vm, 0, l130, 8u32, l129)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l130, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l112, 1i64, host)?;
                                                                l112 = s_i64_0;
                                                                continue 'blk_67;
                                                                break 'blk_67;
                                                            }
                                                        }
                                                        l112 = 0i64;
                                                        'blk_72: {
                                                            'blk_73: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_72;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l95, l112, host)?;
                                                                l131 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l131, 8u32)?;
                                                                l132 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
                                                                'blk_74: {
                                                                    if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l131, 4u32)?;
                                                                        'blk_75: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l132, 0u32)?;
                                                                                'blk_76: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l111, host)?;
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
                                                                'blk_77: {
                                                                    if s_i32_0 != 0 {
                                                                        l133 = l107;
                                                                        l134 = 3i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l112, host)?;
                                                                        l135 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l136 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l136, 0u32, l133)?;
                                                                        ops::i32_store8(vm, 0, l136, 4u32, l134)?;
                                                                        ops::i32_store(vm, 0, l136, 8u32, l135)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l136, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l112, 1i64, host)?;
                                                                l112 = s_i64_0;
                                                                continue 'blk_73;
                                                                break 'blk_73;
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            } else {
                                                s_i32_0 = ops::i32_load(vm, 0, l106, 8u32)?;
                                                l137 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                                                'blk_78: {
                                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                        s_i32_0 = l137;
                                                    } else {
                                                        s_i32_0 = l107;
                                                    }
                                                }
                                                l138 = s_i32_0;
                                                l139 = 0i64;
                                                'blk_79: {
                                                    'blk_80: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l92, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_79;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l92, l139, host)?;
                                                        l140 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l140, 0u32)?;
                                                        'blk_81: {
                                                            if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
                                                                'blk_82: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l140, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l137, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_83: {
                                                            if s_i32_0 != 0 {
                                                                l141 = l138;
                                                                l142 = 0i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l139, host)?;
                                                                l143 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l144 = s_i32_1;
                                                                ops::i32_store(vm, 0, l144, 0u32, l141)?;
                                                                ops::i32_store8(vm, 0, l144, 4u32, l142)?;
                                                                ops::i32_store(vm, 0, l144, 8u32, l143)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l144, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l139, 1i64, host)?;
                                                        l139 = s_i64_0;
                                                        continue 'blk_80;
                                                        break 'blk_80;
                                                    }
                                                }
                                                l139 = 0i64;
                                                'blk_84: {
                                                    'blk_85: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l93, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_84;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l93, l139, host)?;
                                                        l145 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                                                        'blk_86: {
                                                            if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l145, 4u32)?;
                                                                'blk_87: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l145, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l137, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_88: {
                                                            if s_i32_0 != 0 {
                                                                l146 = l138;
                                                                l147 = 1i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l139, host)?;
                                                                l148 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l149 = s_i32_1;
                                                                ops::i32_store(vm, 0, l149, 0u32, l146)?;
                                                                ops::i32_store8(vm, 0, l149, 4u32, l147)?;
                                                                ops::i32_store(vm, 0, l149, 8u32, l148)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l149, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l139, 1i64, host)?;
                                                        l139 = s_i64_0;
                                                        continue 'blk_85;
                                                        break 'blk_85;
                                                    }
                                                }
                                                l139 = 0i64;
                                                'blk_89: {
                                                    'blk_90: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l94, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_89;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l94, l139, host)?;
                                                        l150 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l150, 0u32)?;
                                                        'blk_91: {
                                                            if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l150, 4u32)?;
                                                                'blk_92: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l150, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l137, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_93: {
                                                            if s_i32_0 != 0 {
                                                                l151 = l138;
                                                                l152 = 2i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l139, host)?;
                                                                l153 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l154 = s_i32_1;
                                                                ops::i32_store(vm, 0, l154, 0u32, l151)?;
                                                                ops::i32_store8(vm, 0, l154, 4u32, l152)?;
                                                                ops::i32_store(vm, 0, l154, 8u32, l153)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l154, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l139, 1i64, host)?;
                                                        l139 = s_i64_0;
                                                        continue 'blk_90;
                                                        break 'blk_90;
                                                    }
                                                }
                                                l139 = 0i64;
                                                'blk_94: {
                                                    'blk_95: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l95, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l139, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_94;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l95, l139, host)?;
                                                        l155 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l155, 0u32)?;
                                                        'blk_96: {
                                                            if ops::i32_eq(s_i32_0, l110) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l155, 4u32)?;
                                                                'blk_97: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l155, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l137, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_98: {
                                                            if s_i32_0 != 0 {
                                                                l156 = l138;
                                                                l157 = 3i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l139, host)?;
                                                                l158 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l159 = s_i32_1;
                                                                ops::i32_store(vm, 0, l159, 0u32, l156)?;
                                                                ops::i32_store8(vm, 0, l159, 4u32, l157)?;
                                                                ops::i32_store(vm, 0, l159, 8u32, l158)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l98, l159, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l139, 1i64, host)?;
                                                        l139 = s_i64_0;
                                                        continue 'blk_95;
                                                        break 'blk_95;
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l108, 1i64, host)?;
                                l108 = s_i64_0;
                                continue 'blk_49;
                                break 'blk_49;
                            }
                        }
                        'blk_99: {
                            if ops::i32_eqz(l105) != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_100: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                    }
                    l102 = ops::i32_add(l102, 1i32);
                    continue 'blk_46;
                    break 'blk_46;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l98, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l96, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_44;
            break 'blk_44;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l96, host)?;
    l160 = s_i32_0;
    l161 = l89;
    l162 = l90;
    l163 = l91;
    l164 = l92;
    l165 = l93;
    l166 = l94;
    l167 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l168 = s_i32_0;
    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
    ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
    l169 = l168;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
    ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
    l171 = l170;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 36i32, host)?;
    l172 = s_i32_0;
    ops::i32_store(vm, 0, l172, 0u32, l161)?;
    ops::i32_store(vm, 0, l172, 4u32, l162)?;
    ops::i32_store(vm, 0, l172, 8u32, l163)?;
    ops::i32_store(vm, 0, l172, 12u32, l164)?;
    ops::i32_store(vm, 0, l172, 16u32, l165)?;
    ops::i32_store(vm, 0, l172, 20u32, l166)?;
    ops::i32_store(vm, 0, l172, 24u32, l167)?;
    ops::i32_store(vm, 0, l172, 28u32, l169)?;
    ops::i32_store(vm, 0, l172, 32u32, l171)?;
    l173 = l172;
    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l174 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l175 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l176 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l177 = s_i32_0;
    l9 = 0i64;
    'blk_101: {
        'blk_102: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_101;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l178 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l178, 0u32)?;
            l179 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l9, host)?;
            l180 = s_i32_0;
            l181 = l180;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l160, l9, host)?;
            l182 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l183 = s_i32_0;
            ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
            ops::i32_store(vm, 0, l183, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l183, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
            l184 = l183;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l185 = s_i32_0;
            ops::i32_store(vm, 0, l185, 0u32, l181)?;
            ops::i32_store(vm, 0, l185, 4u32, l182)?;
            ops::i32_store(vm, 0, l185, 8u32, l184)?;
            l186 = l185;
            s_i32_0 = ops::i32_load(vm, 0, l178, 40u32)?;
            l187 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l187, 0u32)?;
            l188 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l187, 4u32)?;
            l189 = s_i32_0;
            l190 = 0i32;
            'blk_103: {
                'blk_104: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l190, l189) != 0 {
                        break 'blk_103;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l188, ops::i32_mul(l190, 4i32)), 0u32)?;
                    l191 = s_i32_0;
                    'blk_105: {
                        s_i32_0 = ops::i32_load(vm, 0, l191, 12u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l192 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l191, 12u32)?;
                        l193 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l193, 0u32)?;
                        l194 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l193, 4u32)?;
                        l195 = s_i32_0;
                        l196 = 0i32;
                        'blk_106: {
                            'blk_107: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l196, l195) != 0 {
                                    break 'blk_106;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l194, ops::i32_mul(l196, 4i32)), 0u32)?;
                                l197 = s_i32_0;
                                'blk_108: {
                                    s_i32_4 = ops::i32_load(vm, 0, l197, 4u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l173, l186, l179, s_i32_4, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l192, s_i32_1, host)?;
                                }
                                l196 = ops::i32_add(l196, 1i32);
                                continue 'blk_107;
                                break 'blk_107;
                            }
                        }
                        l198 = l180;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                        l199 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l191, 4u32)?;
                        l200 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l191, 8u32)?;
                        l201 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l192, host)?;
                        l202 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l203 = s_i32_1;
                        ops::i32_store(vm, 0, l203, 0u32, l198)?;
                        ops::i32_store8(vm, 0, l203, 4u32, l199)?;
                        ops::i32_store(vm, 0, l203, 8u32, l200)?;
                        ops::i32_store(vm, 0, l203, 12u32, l201)?;
                        ops::i32_store(vm, 0, l203, 16u32, l202)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l174, l203, host)?;
                    }
                    l190 = ops::i32_add(l190, 1i32);
                    continue 'blk_104;
                    break 'blk_104;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l178, 44u32)?;
            l204 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l204, 0u32)?;
            l205 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l204, 4u32)?;
            l206 = s_i32_0;
            l207 = 0i32;
            'blk_109: {
                'blk_110: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l207, l206) != 0 {
                        break 'blk_109;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l205, ops::i32_mul(l207, 4i32)), 0u32)?;
                    l208 = s_i32_0;
                    'blk_111: {
                        s_i32_0 = ops::i32_load(vm, 0, l208, 12u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l209 = s_i32_0;
                        l210 = 0i64;
                        'blk_112: {
                            'blk_113: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l208, 12u32)?;
                                s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l210, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_112;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l208, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, l210, host)?;
                                l211 = s_i32_0;
                                l212 = 0i64;
                                'blk_114: {
                                    'blk_115: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l212, l210)) != 0 {
                                            break 'blk_114;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l208, 12u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, l212, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l211, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                        'blk_116: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l212, 1i64, host)?;
                                        l212 = s_i64_0;
                                        continue 'blk_115;
                                        break 'blk_115;
                                    }
                                }
                                s_i32_3 = ops::i32_load(vm, 0, l211, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l173, l186, 1i32, s_i32_3, host)?;
                                l213 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l213, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                                'blk_117: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l211, 0u32)?;
                                l214 = s_i32_1;
                                l215 = l213;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                                l216 = s_i32_1;
                                ops::i32_store(vm, 0, l216, 0u32, l214)?;
                                ops::i32_store(vm, 0, l216, 4u32, l215)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l209, l216, host)?;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l210, 1i64, host)?;
                                l210 = s_i64_0;
                                continue 'blk_113;
                                break 'blk_113;
                            }
                        }
                        l217 = l180;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l208, 0u32)?;
                        l218 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l208, 4u32)?;
                        l219 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l208, 8u32)?;
                        l220 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l209, host)?;
                        l221 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l222 = s_i32_1;
                        ops::i32_store(vm, 0, l222, 0u32, l217)?;
                        ops::i32_store8(vm, 0, l222, 4u32, l218)?;
                        ops::i32_store(vm, 0, l222, 8u32, l219)?;
                        ops::i32_store(vm, 0, l222, 12u32, l220)?;
                        ops::i32_store(vm, 0, l222, 16u32, l221)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l175, l222, host)?;
                    }
                    l207 = ops::i32_add(l207, 1i32);
                    continue 'blk_110;
                    break 'blk_110;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l178, 48u32)?;
            l223 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l223, 0u32)?;
            l224 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l223, 4u32)?;
            l225 = s_i32_0;
            l226 = 0i32;
            'blk_118: {
                'blk_119: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l226, l225) != 0 {
                        break 'blk_118;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l224, ops::i32_mul(l226, 4i32)), 0u32)?;
                    l227 = s_i32_0;
                    'blk_120: {
                        s_i32_3 = ops::i32_load(vm, 0, l227, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l173, l186, 1i32, s_i32_3, host)?;
                        l228 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l228, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                        'blk_121: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l229 = l180;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l227, 0u32)?;
                        l230 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l227, 1u32)?;
                        l231 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l227, 4u32)?;
                        l232 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l227, 8u32)?;
                        l233 = s_i32_1;
                        l234 = l228;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l235 = s_i32_1;
                        ops::i32_store(vm, 0, l235, 0u32, l229)?;
                        ops::i32_store8(vm, 0, l235, 4u32, l230)?;
                        ops::i32_store8(vm, 0, l235, 5u32, l231)?;
                        ops::i32_store(vm, 0, l235, 8u32, l232)?;
                        ops::i32_store(vm, 0, l235, 12u32, l233)?;
                        ops::i32_store(vm, 0, l235, 16u32, l234)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l176, l235, host)?;
                    }
                    l226 = ops::i32_add(l226, 1i32);
                    continue 'blk_119;
                    break 'blk_119;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l178, 52u32)?;
            l236 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l236, 0u32)?;
            l237 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l236, 4u32)?;
            l238 = s_i32_0;
            l239 = 0i32;
            'blk_122: {
                'blk_123: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l239, l238) != 0 {
                        break 'blk_122;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l237, ops::i32_mul(l239, 4i32)), 0u32)?;
                    l240 = s_i32_0;
                    'blk_124: {
                        s_i32_0 = ops::i32_load(vm, 0, l240, 12u32)?;
                        l241 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l242 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l241, 4u32)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                        l243 = s_i32_0;
                        l244 = 0i64;
                        'blk_125: {
                            'blk_126: loop {
                                vm.deduct_1(host)?;
                                s_i32_1 = ops::i32_load(vm, 0, l241, 4u32)?;
                                if ops::i32_eqz(ops::i64_lt_u(l244, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                    break 'blk_125;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l241, l244, host)?;
                                l245 = s_i32_0;
                                l246 = 0i64;
                                'blk_127: {
                                    'blk_128: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l246, l244)) != 0 {
                                            break 'blk_127;
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l241, l246, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l245, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                        'blk_129: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l246, 1i64, host)?;
                                        l246 = s_i64_0;
                                        continue 'blk_128;
                                        break 'blk_128;
                                    }
                                }
                                s_i32_0 = ops::i32_load8_u(vm, 0, l245, 4u32)?;
                                'blk_130: {
                                    if s_i32_0 != 0 {
                                        s_i32_3 = ops::i32_load(vm, 0, l245, 8u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l173, l186, 1i32, s_i32_3, host)?;
                                        l247 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l247, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                                        'blk_131: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l243, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l248 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l243, l247, host)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l245, 0u32)?;
                                        l249 = s_i32_1;
                                        l250 = 1i32;
                                        l251 = l247;
                                        l252 = l248;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                        l253 = s_i32_1;
                                        ops::i32_store(vm, 0, l253, 0u32, l249)?;
                                        ops::i32_store8(vm, 0, l253, 4u32, l250)?;
                                        ops::i32_store(vm, 0, l253, 8u32, l251)?;
                                        ops::i32_store(vm, 0, l253, 12u32, l252)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l242, l253, host)?;
                                    } else {
                                        s_i32_1 = ops::i32_load(vm, 0, l245, 0u32)?;
                                        l254 = s_i32_1;
                                        l255 = 0i32;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 0i32, host)?;
                                        l256 = s_i32_1;
                                        l257 = 0i32;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                                        l258 = s_i32_1;
                                        ops::i32_store(vm, 0, l258, 0u32, l254)?;
                                        ops::i32_store8(vm, 0, l258, 4u32, l255)?;
                                        ops::i32_store(vm, 0, l258, 8u32, l256)?;
                                        ops::i32_store(vm, 0, l258, 12u32, l257)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l242, l258, host)?;
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l244, 1i64, host)?;
                                l244 = s_i64_0;
                                continue 'blk_126;
                                break 'blk_126;
                            }
                        }
                        l259 = l180;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l240, 0u32)?;
                        l260 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l240, 4u32)?;
                        l261 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l240, 8u32)?;
                        l262 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l242, host)?;
                        l263 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l243, host)?;
                        l264 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 24i32, host)?;
                        l265 = s_i32_1;
                        ops::i32_store(vm, 0, l265, 0u32, l259)?;
                        ops::i32_store8(vm, 0, l265, 4u32, l260)?;
                        ops::i32_store(vm, 0, l265, 8u32, l261)?;
                        ops::i32_store(vm, 0, l265, 12u32, l262)?;
                        ops::i32_store(vm, 0, l265, 16u32, l263)?;
                        ops::i32_store(vm, 0, l265, 20u32, l264)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l177, l265, host)?;
                    }
                    l239 = ops::i32_add(l239, 1i32);
                    continue 'blk_123;
                    break 'blk_123;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_102;
            break 'blk_102;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l174, host)?;
    l266 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l175, host)?;
    l267 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l176, host)?;
    l268 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l177, host)?;
    l269 = s_i32_0;
    l270 = l89;
    l271 = l90;
    l272 = l91;
    l273 = l266;
    l274 = l267;
    l275 = l268;
    l276 = l269;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l277 = s_i32_0;
    ops::i32_store(vm, 0, l277, 0u32, ops::i32_add(l277, 16i32))?;
    ops::i32_store(vm, 0, l277, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l277, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l277, 12u32, 1i32)?;
    l278 = l277;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l279 = s_i32_0;
    ops::i32_store(vm, 0, l279, 0u32, ops::i32_add(l279, 16i32))?;
    ops::i32_store(vm, 0, l279, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l279, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l279, 12u32, 1i32)?;
    l280 = l279;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 36i32, host)?;
    l281 = s_i32_0;
    ops::i32_store(vm, 0, l281, 0u32, l270)?;
    ops::i32_store(vm, 0, l281, 4u32, l271)?;
    ops::i32_store(vm, 0, l281, 8u32, l272)?;
    ops::i32_store(vm, 0, l281, 12u32, l273)?;
    ops::i32_store(vm, 0, l281, 16u32, l274)?;
    ops::i32_store(vm, 0, l281, 20u32, l275)?;
    ops::i32_store(vm, 0, l281, 24u32, l276)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l281, 28u32, l278)?;
    ops::i32_store(vm, 0, l281, 32u32, l280)?;
    l282 = l281;
    dispatch.call_p_i32_ret_void(vm, c_map, 15usize, l282, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l283 = s_i32_0;
    l284 = l266;
    s_i32_0 = ops::i32_load(vm, 0, l284, 0u32)?;
    l285 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l284, 4u32)?;
    l286 = s_i32_0;
    l287 = 0i32;
    'blk_132: {
        'blk_133: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l287, l286) != 0 {
                break 'blk_132;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l285, ops::i32_mul(l287, 4i32)), 0u32)?;
            l288 = s_i32_0;
            'blk_134: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l288, 4u32)?;
                'blk_135: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l288, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_136: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l288, 0u32)?;
                        l289 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l288, 12u32)?;
                        l290 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                        l291 = s_i32_1;
                        ops::i32_store(vm, 0, l291, 0u32, l289)?;
                        ops::i32_store(vm, 0, l291, 4u32, l290)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l283, l291, host)?;
                    } else {
                    }
                }
            }
            l287 = ops::i32_add(l287, 1i32);
            continue 'blk_133;
            break 'blk_133;
        }
    }
    l292 = l267;
    s_i32_0 = ops::i32_load(vm, 0, l292, 0u32)?;
    l293 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l292, 4u32)?;
    l294 = s_i32_0;
    l295 = 0i32;
    'blk_137: {
        'blk_138: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l295, l294) != 0 {
                break 'blk_137;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l293, ops::i32_mul(l295, 4i32)), 0u32)?;
            l296 = s_i32_0;
            'blk_139: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l296, 4u32)?;
                'blk_140: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l296, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_141: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l296, 0u32)?;
                        l297 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l296, 12u32)?;
                        l298 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                        l299 = s_i32_1;
                        ops::i32_store(vm, 0, l299, 0u32, l297)?;
                        ops::i32_store(vm, 0, l299, 4u32, l298)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l283, l299, host)?;
                    } else {
                    }
                }
            }
            l295 = ops::i32_add(l295, 1i32);
            continue 'blk_138;
            break 'blk_138;
        }
    }
    l300 = l268;
    s_i32_0 = ops::i32_load(vm, 0, l300, 0u32)?;
    l301 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l300, 4u32)?;
    l302 = s_i32_0;
    l303 = 0i32;
    'blk_142: {
        'blk_143: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l303, l302) != 0 {
                break 'blk_142;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l301, ops::i32_mul(l303, 4i32)), 0u32)?;
            l304 = s_i32_0;
            'blk_144: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l304, 4u32)?;
                'blk_145: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l304, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_146: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l304, 0u32)?;
                        l305 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l304, 12u32)?;
                        l306 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                        l307 = s_i32_1;
                        ops::i32_store(vm, 0, l307, 0u32, l305)?;
                        ops::i32_store(vm, 0, l307, 4u32, l306)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l283, l307, host)?;
                    } else {
                    }
                }
            }
            l303 = ops::i32_add(l303, 1i32);
            continue 'blk_143;
            break 'blk_143;
        }
    }
    l308 = l269;
    s_i32_0 = ops::i32_load(vm, 0, l308, 0u32)?;
    l309 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l308, 4u32)?;
    l310 = s_i32_0;
    l311 = 0i32;
    'blk_147: {
        'blk_148: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l311, l310) != 0 {
                break 'blk_147;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l309, ops::i32_mul(l311, 4i32)), 0u32)?;
            l312 = s_i32_0;
            'blk_149: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l312, 4u32)?;
                'blk_150: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l312, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_151: {
                    if s_i32_0 != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l312, 0u32)?;
                        l313 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l312, 12u32)?;
                        l314 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                        l315 = s_i32_1;
                        ops::i32_store(vm, 0, l315, 0u32, l313)?;
                        ops::i32_store(vm, 0, l315, 4u32, l314)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l283, l315, host)?;
                    } else {
                    }
                }
            }
            l311 = ops::i32_add(l311, 1i32);
            continue 'blk_148;
            break 'blk_148;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l283, host)?;
    l316 = s_i32_0;
    l317 = 0i64;
    'blk_152: {
        'blk_153: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l316, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l317, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_152;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l316, l317, host)?;
            l318 = s_i32_0;
            l319 = 0i64;
            'blk_154: {
                'blk_155: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l319, l317)) != 0 {
                        break 'blk_154;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l316, l319, host)?;
                    l320 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l318, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l320, 0u32)?;
                    'blk_156: {
                        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l318, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l91, ops::i64_extend_i32_u(s_i32_1), host)?;
                            s_i32_2 = ops::i32_load(vm, 0, l320, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l91, ops::i64_extend_i32_u(s_i32_2), host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                            'blk_157: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l318, 4u32)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l320, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_158: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l319, 1i64, host)?;
                    l319 = s_i64_0;
                    continue 'blk_155;
                    break 'blk_155;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l317, 1i64, host)?;
            l317 = s_i64_0;
            continue 'blk_153;
            break 'blk_153;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l321 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l322 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l323 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l324 = s_i32_0;
    l9 = 0i64;
    'blk_159: {
        'blk_160: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_159;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l325 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l325, 0u32)?;
            l326 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l9, host)?;
            l327 = s_i32_0;
            l328 = l327;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l160, l9, host)?;
            l329 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l330 = s_i32_0;
            ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
            ops::i32_store(vm, 0, l330, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
            l331 = l330;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l332 = s_i32_0;
            ops::i32_store(vm, 0, l332, 0u32, l328)?;
            ops::i32_store(vm, 0, l332, 4u32, l329)?;
            ops::i32_store(vm, 0, l332, 8u32, l331)?;
            l333 = l332;
            s_i32_0 = ops::i32_load(vm, 0, l325, 56u32)?;
            l334 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l334, 0u32)?;
            l335 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l334, 4u32)?;
            l336 = s_i32_0;
            l337 = 0i32;
            'blk_161: {
                'blk_162: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l337, l336) != 0 {
                        break 'blk_161;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l335, ops::i32_mul(l337, 4i32)), 0u32)?;
                    l338 = s_i32_0;
                    'blk_163: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l338, 0u32)?;
                        'blk_164: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l325, 24u32)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_165: {
                            if s_i32_0 != 0 {
                                l339 = 0i64;
                                'blk_166: {
                                    'blk_167: loop {
                                        vm.deduct_1(host)?;
                                        s_i32_1 = ops::i32_load(vm, 0, l321, 4u32)?;
                                        if ops::i32_eqz(ops::i64_lt_u(l339, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                            break 'blk_166;
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l321, l339, host)?;
                                        l340 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l340, 0u32)?;
                                        'blk_168: {
                                            if ops::i32_ne(s_i32_0, l327) != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l340, 4u32)?;
                                                'blk_169: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_1 = ops::i32_load(vm, 0, l340, 0u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                                                        'blk_170: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_1 = ops::i32_load(vm, 0, l340, 0u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l91, ops::i64_extend_i32_u(s_i32_1), host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l325, 32u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                                                'blk_171: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l340, 12u32)?;
                                                                        s_i32_1 = ops::i32_load(vm, 0, l338, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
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
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_172: {
                                            if s_i32_0 != 0 {
                                                return Err(WasmTrap::Unreachable);
                                            } else {
                                            }
                                        }
                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l339, 1i64, host)?;
                                        l339 = s_i64_0;
                                        continue 'blk_167;
                                        break 'blk_167;
                                    }
                                }
                            } else {
                            }
                        }
                        s_i32_3 = ops::i32_load(vm, 0, l338, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l282, l333, l326, s_i32_3, host)?;
                        l341 = s_i32_0;
                        'blk_173: {
                            if l326 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l341, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_174: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        'blk_175: {
                            if l326 != 0 {
                                s_i32_0 = l341;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l91, l266, l341, host)?;
                            }
                        }
                        l342 = s_i32_0;
                        l343 = l327;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l338, 0u32)?;
                        l344 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l338, 4u32)?;
                        l345 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l338, 12u32)?;
                        l346 = s_i32_1;
                        l347 = l342;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
                        l348 = s_i32_1;
                        ops::i32_store(vm, 0, l348, 0u32, l343)?;
                        ops::i32_store8(vm, 0, l348, 4u32, l344)?;
                        ops::i32_store(vm, 0, l348, 8u32, l345)?;
                        ops::i32_store(vm, 0, l348, 12u32, l346)?;
                        ops::i32_store(vm, 0, l348, 16u32, l347)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l321, l348, host)?;
                    }
                    l337 = ops::i32_add(l337, 1i32);
                    continue 'blk_162;
                    break 'blk_162;
                }
            }
            l349 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l325, 60u32)?;
            l350 = s_i32_0;
            'blk_176: {
                'blk_177: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l350, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l349, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_176;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l350, l349, host)?;
                    l351 = s_i32_0;
                    s_i32_3 = ops::i32_load(vm, 0, l351, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l282, l333, l326, s_i32_3, host)?;
                    l352 = s_i32_0;
                    'blk_178: {
                        if l326 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l352, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_179: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    'blk_180: {
                        if l326 != 0 {
                            s_i32_0 = l352;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l91, l266, l352, host)?;
                        }
                    }
                    l353 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l351, 16u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                    l354 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l351, 16u32)?;
                    l355 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l355, 0u32)?;
                    l356 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l355, 4u32)?;
                    l357 = s_i32_0;
                    l358 = 0i32;
                    'blk_181: {
                        'blk_182: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l358, l357) != 0 {
                                break 'blk_181;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l356, ops::i32_mul(l358, 4i32)), 0u32)?;
                            l359 = s_i32_0;
                            'blk_183: {
                                s_i32_3 = ops::i32_load(vm, 0, l359, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l282, l333, l326, s_i32_3, host)?;
                                l360 = s_i32_0;
                                'blk_184: {
                                    if l326 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l360, 0u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_0, 17i32, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_185: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                'blk_186: {
                                    if l326 != 0 {
                                        s_i32_0 = l360;
                                    } else {
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l91, l266, l360, host)?;
                                    }
                                }
                                l361 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l354, l361, host)?;
                            }
                            l358 = ops::i32_add(l358, 1i32);
                            continue 'blk_182;
                            break 'blk_182;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l354, host)?;
                    l362 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l351, 12u32)?;
                    l363 = s_i32_0;
                    l364 = l363;
                    l365 = 0i64;
                    'blk_187: {
                        'blk_188: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l322, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l365, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_187;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l322, l365, host)?;
                            l366 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l366, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l363, host)?;
                            'blk_189: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l366, 0u32)?;
                                    l367 = s_i32_0;
                                    l368 = ops::i32_eq(l367, l327);
                                    'blk_190: {
                                        if ops::i32_eqz(l368) != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l325, 24u32)?;
                                            'blk_191: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(l367), host)?;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 24u32)?;
                                                    'blk_192: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l91, ops::i64_extend_i32_u(l367), host)?;
                                                            s_i32_1 = ops::i32_load(vm, 0, l325, 32u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                                                            'blk_193: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                                                                    'blk_194: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l366, 4u32)?;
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
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l369 = s_i32_0;
                                    'blk_195: {
                                        if l369 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l366, 24u32)?;
                                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l362, 4u32)?;
                                            'blk_196: {
                                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l366, 24u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, s_i32_0, l362, host)?;
                                            'blk_197: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_198: {
                                        if l326 != 0 {
                                            'blk_199: {
                                                if l368 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = l369;
                                                }
                                            }
                                            'blk_200: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l366, 24u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l282, s_i32_1, l362, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_201: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 25i32, host)?;
                                            l370 = s_i32_0;
                                            ops::i32_store(vm, 0, l370, 0u32, ops::i32_add(l370, 16i32))?;
                                            ops::i32_store(vm, 0, l370, 4u32, 9i32)?;
                                            ops::i32_store(vm, 0, l370, 8u32, 9i32)?;
                                            ops::i32_store(vm, 0, l370, 12u32, 1i32)?;
                                            ops::i64_store(vm, 0, l370, 16u32, 7815556659080814431i64)?;
                                            ops::i32_store8(vm, 0, l370, 24u32, 95i32)?;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 20usize, ops::i64_extend_i32_u(l327), host)?;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 17i32, host)?;
                                            l371 = s_i32_2;
                                            ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
                                            ops::i32_store(vm, 0, l371, 4u32, 1i32)?;
                                            ops::i32_store(vm, 0, l371, 8u32, 1i32)?;
                                            ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l371, 16u32, 95i32)?;
                                            s_i32_3 = dispatch.call_p_i64_ret_i32(vm, c_map, 20usize, l349, host)?;
                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 17i32, host)?;
                                            l372 = s_i32_4;
                                            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
                                            ops::i32_store(vm, 0, l372, 4u32, 1i32)?;
                                            ops::i32_store(vm, 0, l372, 8u32, 1i32)?;
                                            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l372, 16u32, 95i32)?;
                                            s_i32_4 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l372, l363, host)?;
                                            s_i32_3 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_3, s_i32_4, host)?;
                                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l371, s_i32_3, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_1, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, l370, s_i32_1, host)?;
                                            l364 = s_i32_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l365, 1i64, host)?;
                            l365 = s_i64_0;
                            continue 'blk_188;
                            break 'blk_188;
                        }
                    }
                    l373 = l327;
                    s_i32_1 = ops::i32_load8_u(vm, 0, l351, 0u32)?;
                    l374 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l351, 4u32)?;
                    l375 = s_i32_1;
                    l376 = l363;
                    l377 = l364;
                    l378 = l353;
                    l379 = l362;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 28i32, host)?;
                    l380 = s_i32_1;
                    ops::i32_store(vm, 0, l380, 0u32, l373)?;
                    ops::i32_store8(vm, 0, l380, 4u32, l374)?;
                    ops::i32_store(vm, 0, l380, 8u32, l375)?;
                    ops::i32_store(vm, 0, l380, 12u32, l376)?;
                    ops::i32_store(vm, 0, l380, 16u32, l377)?;
                    ops::i32_store(vm, 0, l380, 20u32, l378)?;
                    ops::i32_store(vm, 0, l380, 24u32, l379)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l322, l380, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l351, 24u32)?;
                    l381 = s_i32_0;
                    'blk_202: {
                        if l326 != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l381, 4u32)?;
                            'blk_203: {
                                if ops::i32_ne(s_i32_0, 0i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l363, host)?;
                                }
                            }
                        }
                    }
                    l382 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l323, l382, host)?;
                    s_i32_0 = l324;
                    'blk_204: {
                        if l326 != 0 {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                            l383 = s_i32_1;
                            ops::i32_store(vm, 0, l383, 0u32, ops::i32_add(l383, 16i32))?;
                            ops::i32_store(vm, 0, l383, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l383, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l383, 12u32, 1i32)?;
                            s_i32_1 = l383;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l381, 28u32)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l349, 1i64, host)?;
                    l349 = s_i64_0;
                    continue 'blk_177;
                    break 'blk_177;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_160;
            break 'blk_160;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l321, host)?;
    l384 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l322, host)?;
    l385 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l385, 4u32)?;
    l386 = ops::i64_extend_i32_u(s_i32_0);
    l387 = 1i32;
    'blk_205: {
        'blk_206: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l387) != 0 {
                break 'blk_205;
            }
            l387 = 0i32;
            l388 = 0i64;
            'blk_207: {
                'blk_208: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l388, l386)) != 0 {
                        break 'blk_207;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l388, host)?;
                    l389 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l389, 0u32)?;
                    l390 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, l89, ops::i64_extend_i32_u(l390), host)?;
                    'blk_209: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l388, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_210: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_extend_i32_u(l390), host)?;
                            l391 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l324, l388, host)?;
                            l392 = s_i32_0;
                            l393 = 0i32;
                            l394 = l392;
                            s_i32_0 = ops::i32_load(vm, 0, l394, 0u32)?;
                            l395 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l394, 4u32)?;
                            l396 = s_i32_0;
                            l397 = 0i32;
                            'blk_211: {
                                'blk_212: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l397, l396) != 0 {
                                        break 'blk_211;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l395, ops::i32_mul(l397, 4i32)), 0u32)?;
                                    l398 = s_i32_0;
                                    'blk_213: {
                                        s_i32_0 = ops::i32_load(vm, 0, l398, 20u32)?;
                                        l399 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l399, 0u32)?;
                                        'blk_214: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l399, 4u32)?;
                                                l400 = s_i32_0;
                                                l401 = 0i64;
                                                'blk_215: {
                                                    'blk_216: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l401, l386)) != 0 {
                                                            break 'blk_215;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l401, host)?;
                                                        l402 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l402, 8u32)?;
                                                        l403 = s_i32_0;
                                                        s_i32_1 = ops::i32_load(vm, 0, l402, 0u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, l89, ops::i64_extend_i32_u(s_i32_1), host)?;
                                                        'blk_217: {
                                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l403, 0u32)?;
                                                                'blk_218: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l403, 4u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l400, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_219: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l401, host)?;
                                                                'blk_220: {
                                                                    if s_i32_0 != 0 {
                                                                        l393 = 1i32;
                                                                    } else {
                                                                    }
                                                                }
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l401, 1i64, host)?;
                                                        l401 = s_i64_0;
                                                        continue 'blk_216;
                                                        break 'blk_216;
                                                    }
                                                }
                                            } else {
                                                s_i32_0 = ops::i32_load(vm, 0, l399, 8u32)?;
                                                l404 = s_i32_0;
                                                l405 = 0i64;
                                                'blk_221: {
                                                    'blk_222: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l405, l386)) != 0 {
                                                            break 'blk_221;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l405, host)?;
                                                        l406 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l406, 0u32)?;
                                                        'blk_223: {
                                                            if ops::i32_eq(s_i32_0, l390) != 0 {
                                                                s_i32_0 = ops::i32_load(vm, 0, l406, 12u32)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l404, host)?;
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_224: {
                                                            if s_i32_0 != 0 {
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l405, host)?;
                                                                'blk_225: {
                                                                    if s_i32_0 != 0 {
                                                                        l393 = 1i32;
                                                                    } else {
                                                                    }
                                                                }
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l405, 1i64, host)?;
                                                        l405 = s_i64_0;
                                                        continue 'blk_222;
                                                        break 'blk_222;
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, l391, 36u32)?;
                                                l407 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l407, 0u32)?;
                                                l408 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l407, 4u32)?;
                                                l409 = s_i32_0;
                                                l410 = 0i32;
                                                'blk_226: {
                                                    'blk_227: loop {
                                                        vm.deduct_1(host)?;
                                                        if ops::i32_ge_u(l410, l409) != 0 {
                                                            break 'blk_226;
                                                        }
                                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l408, ops::i32_mul(l410, 4i32)), 0u32)?;
                                                        l411 = s_i32_0;
                                                        'blk_228: {
                                                            s_i32_0 = ops::i32_load(vm, 0, l411, 4u32)?;
                                                            l412 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l411, 8u32)?;
                                                            l413 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l411, 12u32)?;
                                                            l414 = s_i32_0;
                                                            l415 = 0i64;
                                                            'blk_229: {
                                                                'blk_230: loop {
                                                                    vm.deduct_1(host)?;
                                                                    if ops::i32_eqz(ops::i64_lt_u(l415, ops::i64_extend_i32_u(l390))) != 0 {
                                                                        break 'blk_229;
                                                                    }
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l415, host)?;
                                                                    l416 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l416, 24u32)?;
                                                                    'blk_231: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l416, 32u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l412, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_232: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l415, host)?;
                                                                            l417 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l413, 0u32)?;
                                                                            'blk_233: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l414, 4u32)?;
                                                                                    'blk_234: {
                                                                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l414, l404, host)?;
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                    'blk_235: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l413, 4u32)?;
                                                                                            l418 = s_i32_0;
                                                                                            l419 = 0i64;
                                                                                            'blk_236: {
                                                                                                'blk_237: loop {
                                                                                                    vm.deduct_1(host)?;
                                                                                                    if ops::i32_eqz(ops::i64_lt_u(l419, l386)) != 0 {
                                                                                                        break 'blk_236;
                                                                                                    }
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l419, host)?;
                                                                                                    l420 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l420, 8u32)?;
                                                                                                    l421 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l420, 0u32)?;
                                                                                                    'blk_238: {
                                                                                                        if ops::i32_eq(s_i32_0, l417) != 0 {
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l420, 4u32)?;
                                                                                                            'blk_239: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l421, 0u32)?;
                                                                                                                    'blk_240: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l421, 4u32)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l418, host)?;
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
                                                                                                    'blk_241: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l419, host)?;
                                                                                                            'blk_242: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l393 = 1i32;
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l419, 1i64, host)?;
                                                                                                    l419 = s_i64_0;
                                                                                                    continue 'blk_237;
                                                                                                    break 'blk_237;
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l413, 8u32)?;
                                                                                    l422 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l414, 4u32)?;
                                                                                    'blk_243: {
                                                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                                                            s_i32_0 = l422;
                                                                                        } else {
                                                                                            s_i32_0 = l414;
                                                                                        }
                                                                                    }
                                                                                    l423 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l423, l404, host)?;
                                                                                    'blk_244: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l424 = 0i64;
                                                                                            'blk_245: {
                                                                                                'blk_246: loop {
                                                                                                    vm.deduct_1(host)?;
                                                                                                    if ops::i32_eqz(ops::i64_lt_u(l424, l386)) != 0 {
                                                                                                        break 'blk_245;
                                                                                                    }
                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l424, host)?;
                                                                                                    l425 = s_i32_0;
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l425, 0u32)?;
                                                                                                    'blk_247: {
                                                                                                        if ops::i32_eq(s_i32_0, l417) != 0 {
                                                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l425, 4u32)?;
                                                                                                            'blk_248: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l425, 12u32)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l422, host)?;
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                            s_i32_0 = 0i32;
                                                                                                        }
                                                                                                    }
                                                                                                    'blk_249: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l424, host)?;
                                                                                                            'blk_250: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    l393 = 1i32;
                                                                                                                } else {
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                        }
                                                                                                    }
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l424, 1i64, host)?;
                                                                                                    l424 = s_i64_0;
                                                                                                    continue 'blk_246;
                                                                                                    break 'blk_246;
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l415, 1i64, host)?;
                                                                    l415 = s_i64_0;
                                                                    continue 'blk_230;
                                                                    break 'blk_230;
                                                                }
                                                            }
                                                        }
                                                        l410 = ops::i32_add(l410, 1i32);
                                                        continue 'blk_227;
                                                        break 'blk_227;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    l397 = ops::i32_add(l397, 1i32);
                                    continue 'blk_212;
                                    break 'blk_212;
                                }
                            }
                            'blk_251: {
                                if l393 != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 25usize, l323, l388, 1i32, host)?;
                                    l387 = 1i32;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l388, 1i64, host)?;
                    l388 = s_i64_0;
                    continue 'blk_208;
                    break 'blk_208;
                }
            }
            continue 'blk_206;
            break 'blk_206;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l386, host)?;
    l426 = s_i32_0;
    l427 = 0i64;
    'blk_252: {
        'blk_253: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l427, l386)) != 0 {
                break 'blk_252;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l385, l427, host)?;
            l428 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l428, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, l89, ops::i64_extend_i32_u(s_i32_1), host)?;
            'blk_254: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l323, l427, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_255: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l429 = s_i32_0;
                    ops::i32_store(vm, 0, l429, 0u32, ops::i32_add(l429, 16i32))?;
                    ops::i32_store(vm, 0, l429, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l429, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l429, 12u32, 1i32)?;
                    s_i32_0 = l429;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l428, 16u32)?;
                }
            }
            l430 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l428, 0u32)?;
            l431 = s_i32_1;
            s_i32_1 = ops::i32_load8_u(vm, 0, l428, 4u32)?;
            l432 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l428, 8u32)?;
            l433 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l428, 12u32)?;
            l434 = s_i32_1;
            l435 = l430;
            s_i32_1 = ops::i32_load(vm, 0, l428, 20u32)?;
            l436 = s_i32_1;
            s_i32_1 = ops::i32_load(vm, 0, l428, 24u32)?;
            l437 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 28i32, host)?;
            l438 = s_i32_1;
            ops::i32_store(vm, 0, l438, 0u32, l431)?;
            ops::i32_store8(vm, 0, l438, 4u32, l432)?;
            ops::i32_store(vm, 0, l438, 8u32, l433)?;
            ops::i32_store(vm, 0, l438, 12u32, l434)?;
            ops::i32_store(vm, 0, l438, 16u32, l435)?;
            ops::i32_store(vm, 0, l438, 20u32, l436)?;
            ops::i32_store(vm, 0, l438, 24u32, l437)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l426, l438, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l427, 1i64, host)?;
            l427 = s_i64_0;
            continue 'blk_253;
            break 'blk_253;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l426, host)?;
    l439 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l440 = s_i32_0;
    l9 = 0i64;
    'blk_256: {
        'blk_257: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l9, l1)) != 0 {
                break 'blk_256;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
            l441 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l9, host)?;
            l442 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
            l443 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l160, l9, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 26usize, l443, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l441, 36u32)?;
            l444 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l444, 0u32)?;
            l445 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l444, 4u32)?;
            l446 = s_i32_0;
            l447 = 0i32;
            'blk_258: {
                'blk_259: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l447, l446) != 0 {
                        break 'blk_258;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l445, ops::i32_mul(l447, 4i32)), 0u32)?;
                    l448 = s_i32_0;
                    'blk_260: {
                        s_i32_0 = ops::i32_load(vm, 0, l448, 4u32)?;
                        l449 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l448, 8u32)?;
                        l450 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l448, 12u32)?;
                        l451 = s_i32_0;
                        l452 = 0i64;
                        'blk_261: {
                            'blk_262: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_eqz(ops::i64_lt_u(l452, l9)) != 0 {
                                    break 'blk_261;
                                }
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l452, host)?;
                                l453 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l453, 24u32)?;
                                'blk_263: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l453, 32u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l449, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_264: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l452, host)?;
                                        l454 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l450, 0u32)?;
                                        'blk_265: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l450, 4u32)?;
                                                l455 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l451, 4u32)?;
                                                'blk_266: {
                                                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                        l456 = 0i64;
                                                        'blk_267: {
                                                            'blk_268: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l384, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l456, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_267;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l384, l456, host)?;
                                                                l457 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l457, 8u32)?;
                                                                l458 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l457, 0u32)?;
                                                                'blk_269: {
                                                                    if ops::i32_eq(s_i32_0, l454) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l457, 4u32)?;
                                                                        'blk_270: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l458, 0u32)?;
                                                                                'blk_271: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l458, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l455, host)?;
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
                                                                'blk_272: {
                                                                    if s_i32_0 != 0 {
                                                                        l459 = l451;
                                                                        l460 = 4i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l456, host)?;
                                                                        l461 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l462 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l462, 0u32, l459)?;
                                                                        ops::i32_store8(vm, 0, l462, 4u32, l460)?;
                                                                        ops::i32_store(vm, 0, l462, 8u32, l461)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l443, l462, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l456, 1i64, host)?;
                                                                l456 = s_i64_0;
                                                                continue 'blk_268;
                                                                break 'blk_268;
                                                            }
                                                        }
                                                        l456 = 0i64;
                                                        'blk_273: {
                                                            'blk_274: loop {
                                                                vm.deduct_1(host)?;
                                                                s_i32_1 = ops::i32_load(vm, 0, l439, 4u32)?;
                                                                if ops::i32_eqz(ops::i64_lt_u(l456, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                                    break 'blk_273;
                                                                }
                                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l439, l456, host)?;
                                                                l463 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l463, 8u32)?;
                                                                l464 = s_i32_0;
                                                                s_i32_0 = ops::i32_load(vm, 0, l463, 0u32)?;
                                                                'blk_275: {
                                                                    if ops::i32_eq(s_i32_0, l454) != 0 {
                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l463, 4u32)?;
                                                                        'blk_276: {
                                                                            if s_i32_0 != 0 {
                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l464, 0u32)?;
                                                                                'blk_277: {
                                                                                    if s_i32_0 != 0 {
                                                                                        s_i32_0 = ops::i32_load(vm, 0, l464, 4u32)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l455, host)?;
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
                                                                'blk_278: {
                                                                    if s_i32_0 != 0 {
                                                                        l465 = l451;
                                                                        l466 = 5i32;
                                                                        s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l456, host)?;
                                                                        l467 = s_i32_1;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                        l468 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l468, 0u32, l465)?;
                                                                        ops::i32_store8(vm, 0, l468, 4u32, l466)?;
                                                                        ops::i32_store(vm, 0, l468, 8u32, l467)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l443, l468, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l456, 1i64, host)?;
                                                                l456 = s_i64_0;
                                                                continue 'blk_274;
                                                                break 'blk_274;
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                            } else {
                                                s_i32_0 = ops::i32_load(vm, 0, l450, 8u32)?;
                                                l469 = s_i32_0;
                                                s_i32_0 = ops::i32_load(vm, 0, l451, 4u32)?;
                                                'blk_279: {
                                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                        s_i32_0 = l469;
                                                    } else {
                                                        s_i32_0 = l451;
                                                    }
                                                }
                                                l470 = s_i32_0;
                                                l471 = 0i64;
                                                'blk_280: {
                                                    'blk_281: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l384, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l471, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_280;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l384, l471, host)?;
                                                        l472 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l472, 0u32)?;
                                                        'blk_282: {
                                                            if ops::i32_eq(s_i32_0, l454) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l472, 4u32)?;
                                                                'blk_283: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l472, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l469, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_284: {
                                                            if s_i32_0 != 0 {
                                                                l473 = l470;
                                                                l474 = 4i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l471, host)?;
                                                                l475 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l476 = s_i32_1;
                                                                ops::i32_store(vm, 0, l476, 0u32, l473)?;
                                                                ops::i32_store8(vm, 0, l476, 4u32, l474)?;
                                                                ops::i32_store(vm, 0, l476, 8u32, l475)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l443, l476, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l471, 1i64, host)?;
                                                        l471 = s_i64_0;
                                                        continue 'blk_281;
                                                        break 'blk_281;
                                                    }
                                                }
                                                l471 = 0i64;
                                                'blk_285: {
                                                    'blk_286: loop {
                                                        vm.deduct_1(host)?;
                                                        s_i32_1 = ops::i32_load(vm, 0, l439, 4u32)?;
                                                        if ops::i32_eqz(ops::i64_lt_u(l471, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                                            break 'blk_285;
                                                        }
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l439, l471, host)?;
                                                        l477 = s_i32_0;
                                                        s_i32_0 = ops::i32_load(vm, 0, l477, 0u32)?;
                                                        'blk_287: {
                                                            if ops::i32_eq(s_i32_0, l454) != 0 {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l477, 4u32)?;
                                                                'blk_288: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l477, 12u32)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l469, host)?;
                                                                    } else {
                                                                        s_i32_0 = 0i32;
                                                                    }
                                                                }
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                        'blk_289: {
                                                            if s_i32_0 != 0 {
                                                                l478 = l470;
                                                                l479 = 5i32;
                                                                s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l471, host)?;
                                                                l480 = s_i32_1;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                                                                l481 = s_i32_1;
                                                                ops::i32_store(vm, 0, l481, 0u32, l478)?;
                                                                ops::i32_store8(vm, 0, l481, 4u32, l479)?;
                                                                ops::i32_store(vm, 0, l481, 8u32, l480)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l443, l481, host)?;
                                                            } else {
                                                            }
                                                        }
                                                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l471, 1i64, host)?;
                                                        l471 = s_i64_0;
                                                        continue 'blk_286;
                                                        break 'blk_286;
                                                    }
                                                }
                                            }
                                        }
                                    } else {
                                    }
                                }
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l452, 1i64, host)?;
                                l452 = s_i64_0;
                                continue 'blk_262;
                                break 'blk_262;
                            }
                        }
                    }
                    l447 = ops::i32_add(l447, 1i32);
                    continue 'blk_259;
                    break 'blk_259;
                }
            }
            l482 = l442;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l443, host)?;
            l483 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l484 = s_i32_1;
            ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
            ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
            l485 = l484;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l486 = s_i32_1;
            ops::i32_store(vm, 0, l486, 0u32, l482)?;
            ops::i32_store(vm, 0, l486, 4u32, l483)?;
            ops::i32_store(vm, 0, l486, 8u32, l485)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l440, l486, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l9, 1i64, host)?;
            l9 = s_i64_0;
            continue 'blk_257;
            break 'blk_257;
        }
    }
    l487 = l89;
    l488 = l90;
    l489 = l91;
    l490 = l266;
    l491 = l267;
    l492 = l268;
    l493 = l269;
    l494 = l384;
    l495 = l439;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 36i32, host)?;
    l496 = s_i32_0;
    ops::i32_store(vm, 0, l496, 0u32, l487)?;
    ops::i32_store(vm, 0, l496, 4u32, l488)?;
    ops::i32_store(vm, 0, l496, 8u32, l489)?;
    ops::i32_store(vm, 0, l496, 12u32, l490)?;
    ops::i32_store(vm, 0, l496, 16u32, l491)?;
    ops::i32_store(vm, 0, l496, 20u32, l492)?;
    ops::i32_store(vm, 0, l496, 24u32, l493)?;
    ops::i32_store(vm, 0, l496, 28u32, l494)?;
    ops::i32_store(vm, 0, l496, 32u32, l495)?;
    l497 = l496;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l440, host)?;
    l498 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
    l499 = s_i32_0;
    ops::i32_store(vm, 0, l499, 0u32, l497)?;
    ops::i32_store(vm, 0, l499, 4u32, l498)?;
    l500 = l499;
    return Ok(l500);
    }

    #[inline(never)]
    pub fn f_a2bbffb5eaf8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 3i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, 9i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_39af1a6240b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 3i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, 11i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_bbc02387632d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 4i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 6i32, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 8i32, host)?;
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_846a1e62d517(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 13i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 16i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_4: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 12i32, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                            return Ok(l5);
                        } else {
                        }
                    }
                } else {
                }
            }
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 16i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 13i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_8: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, 0i64, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 12i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l7 = 1i32;
                            return Ok(l7);
                        } else {
                        }
                    }
                } else {
                }
            }
            l8 = 0i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = 0i32;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 3i32, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 4i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l10 = s_i32_0;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 4i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 6i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 8i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 10i32, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 11i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            l11 = s_i32_0;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 5i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 6i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l12 = s_i32_0;
            return Ok(l12);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 6i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 8i32, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 10i32, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 11i32, host)?;
                        }
                    }
                }
            }
            l13 = s_i32_0;
            return Ok(l13);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 7i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, 8i32, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l14 = s_i32_0;
            return Ok(l14);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 8i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 9i32, host)?;
        }
    }
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 10i32, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 11i32, host)?;
                }
            }
            l15 = s_i32_0;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 10i32, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 11i32, host)?;
            l16 = s_i32_0;
            return Ok(l16);
        } else {
        }
    }
    l17 = 0i32;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_09762e05b0c5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_12983fbfe9a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l1;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l4 = l0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_cbbff01c35f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l6 = s_i32_0;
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
                        s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                        l11 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l5, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_6: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
                                l12 = s_i32_0;
                                return Ok(l12);
                            } else {
                            }
                        }
                    }
                    l9 = ops::i32_add(l9, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l14 = ops::i64_extend_i32_u(s_i32_0);
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l14, 0i64)) != 0 {
                        break 'blk_7;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l14, 1i64, host)?;
                    l14 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                            l16 = s_i32_0;
                            return Ok(l16);
                        } else {
                        }
                    }
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
            l19 = s_i32_0;
            l20 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l20, l19) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                    l21 = s_i32_0;
                    'blk_12: {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                        'blk_13: {
                            if ops::i32_eq(s_i32_0, l4) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_14: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l21, 16u32)?;
                                l22 = s_i32_0;
                                return Ok(l22);
                            } else {
                            }
                        }
                    }
                    l20 = ops::i32_add(l20, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l25 = s_i32_0;
            l26 = 0i32;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l26, l25) != 0 {
                        break 'blk_15;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l24, ops::i32_mul(l26, 4i32)), 0u32)?;
                    l27 = s_i32_0;
                    'blk_17: {
                        s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l13, host)?;
                        'blk_18: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 4i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_19: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
                                s_i32_1 = ops::i32_load(vm, 0, l27, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                                l28 = s_i32_0;
                                return Ok(l28);
                            } else {
                            }
                        }
                    }
                    l26 = ops::i32_add(l26, 1i32);
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ed118a1656df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l3, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l4 = 0i32;
                    return Ok(l4);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l5 = 1i32;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_895d6a23e2c0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l6 = s_i32_0;
            l7 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l8 = s_i32_0;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l8, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l6, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l9, 16u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            'blk_6: {
                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l9, 24u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, host)?;
                            'blk_7: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l11 = 0i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l7, host)?;
                            l12 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l9, 20u32)?;
                            l13 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                            ops::i32_store(vm, 0, l14, 4u32, l12)?;
                            ops::i32_store(vm, 0, l14, 8u32, l13)?;
                            l15 = l14;
                            return Ok(l15);
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l7, 1i64, host)?;
                    l7 = s_i64_0;
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            l17 = ops::i64_extend_i32_u(s_i32_0);
            'blk_8: {
                'blk_9: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l17, 0i64)) != 0 {
                        break 'blk_8;
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, 1i64, host)?;
                    l17 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, s_i32_0, l17, host)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l16, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, host)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l19 = 1i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l17, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                            ops::i32_store(vm, 0, l22, 4u32, l20)?;
                            ops::i32_store(vm, 0, l22, 8u32, l21)?;
                            l23 = l22;
                            return Ok(l23);
                        } else {
                        }
                    }
                    continue 'blk_9;
                    break 'blk_9;
                }
            }
            l24 = 0i32;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 0i32, host)?;
            l26 = s_i32_0;
            l27 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l28 = s_i32_0;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l28, l27, host)?;
                    l29 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                    'blk_14: {
                        if ops::i32_eq(s_i32_0, l5) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l29, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l16, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l29, 24u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l27, host)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 20u32)?;
                                    l26 = s_i32_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
            l32 = s_i32_0;
            l33 = 0i32;
            'blk_17: {
                'blk_18: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l33, l32) != 0 {
                        break 'blk_17;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                    l34 = s_i32_0;
                    'blk_19: {
                        s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l16, host)?;
                        'blk_20: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l34, 4u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 5i32, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_21: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l34, 8u32)?;
                                l35 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l28, ops::i64_extend_i32_u(l35), host)?;
                                l36 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l36, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, host)?;
                                'blk_22: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, 1i32, host)?;
                                        l24 = s_i32_0;
                                        l25 = l35;
                                        s_i32_0 = ops::i32_load(vm, 0, l36, 20u32)?;
                                        l26 = s_i32_0;
                                    } else {
                                    }
                                }
                            } else {
                            }
                        }
                    }
                    l33 = ops::i32_add(l33, 1i32);
                    continue 'blk_18;
                    break 'blk_18;
                }
            }
            'blk_23: {
                if ops::i32_ne(l24, 1i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l28, ops::i64_extend_i32_u(l25), host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_24: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l37 = 0i32;
            l38 = l25;
            l39 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            s_i32_0 = l40;
        }
    }
    l41 = s_i32_0;
    return Ok(l41);
    }

    #[inline(never)]
    pub fn f_8501d18d06be_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 203i32) != 0 {
            let __t0 = 3i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 208i32) != 0 {
            let __t1 = 4i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t1);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 207i32) != 0 {
            let __t2 = 5i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t2);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 210i32) != 0 {
            let __t3 = 6i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t3);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 209i32) != 0 {
            let __t4 = 7i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t4);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_eq(l0, 212i32) != 0 {
            let __t5 = 8i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t5);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l0, 211i32) != 0 {
            let __t6 = 9i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t6);
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l0, 199i32) != 0 {
            let __t7 = 10i32;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t7);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_8501d18d06be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8501d18d06be_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dfe71ad71480_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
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
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
        l4 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 24u32)?;
        l6 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l3, 28u32)?;
        l7 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 0i32, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                let __t0 = 2i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 1i32, host)?;
        'blk_2: {
            if s_i32_0 != 0 {
                let __t1 = ops::i32_and(l5, 65535i32);
                return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 2i32, host)?;
        'blk_3: {
            if s_i32_0 != 0 {
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 3i32, host)?;
                let __t2 = 16i32;
                let __t3 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t2, __t3);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 3i32, host)?;
        'blk_4: {
            if s_i32_0 != 0 {
                let __t4 = 14i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 4i32, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                let __t5 = 12i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t5);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 5i32, host)?;
        'blk_6: {
            if s_i32_0 != 0 {
                let __t6 = 15i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t6);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 6i32, host)?;
        'blk_7: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t7 = 16i32;
                let __t8 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t7, __t8);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 7i32, host)?;
        'blk_8: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                l8 = s_i32_0;
                l9 = 0i32;
                l10 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                l11 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                l12 = s_i32_0;
                l13 = 0i32;
                'blk_9: {
                    'blk_10: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l13, l12) != 0 {
                            break 'blk_9;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l11, ops::i32_mul(l13, 4i32)), 0u32)?;
                        l14 = s_i32_0;
                        'blk_11: {
                            vm.enter_call()?;
                            let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, l14, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l15 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l9 = 1i32;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l8, l15, host)?;
                        }
                        l13 = ops::i32_add(l13, 1i32);
                        continue 'blk_10;
                        break 'blk_10;
                    }
                }
                'blk_13: {
                    if l9 != 0 {
                        let __t9 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t9);
                    } else {
                        l16 = 18i32;
                        l17 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l8, host)?;
                        l18 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                        ops::i32_store(vm, 0, l19, 4u32, l17)?;
                        ops::i32_store(vm, 0, l19, 8u32, l18)?;
                        l20 = l19;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 8i32, host)?;
        'blk_14: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_15: {
                    if s_i32_0 != 0 {
                        let __t10 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t10);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 18i32, host)?;
                'blk_16: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(l5), host)?;
                        l22 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 21i32, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 16u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(l5), host)?;
                        l23 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 9i32, host)?;
        'blk_18: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                let __t11 = l0;
                let __t12 = l1;
                let __t13 = l2;
                let __t14 = s_i32_3;
                l0 = __t11;
                l1 = __t12;
                l2 = __t13;
                l3 = __t14;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 10i32, host)?;
        'blk_19: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t15 = 17i32;
                let __t16 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t15, __t16);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 11i32, host)?;
        'blk_20: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                let __t17 = l0;
                let __t18 = l1;
                let __t19 = l2;
                let __t20 = s_i32_3;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 11usize, __t17, __t18, __t19, __t20);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, 12i32, host)?;
        'blk_21: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, 15i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_22: {
            if s_i32_0 != 0 {
                let __t21 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t21);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 16i32, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                l24 = s_i32_0;
                l25 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_24: {
                    'blk_25: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_24;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_26: {
                            vm.enter_call()?;
                            let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, l29, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l24, s_i32_1, host)?;
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_25;
                        break 'blk_25;
                    }
                }
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l24, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l0, l1, l2, s_i32_3, s_i32_4, host)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
                l31 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 17i32, host)?;
        'blk_27: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l33 = s_i32_0;
                l34 = l7;
                vm.deduct_1(host)?;
                s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                l36 = s_i32_0;
                l37 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l37, l36) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                        l38 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 15i32, host)?;
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l38, 40u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
                                    l39 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 16u32)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l39, 16u32)?;
                                    l41 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                    l42 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                                    l43 = s_i32_0;
                                    l44 = 0i32;
                                    'blk_32: {
                                        'blk_33: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l44, l43) != 0 {
                                                break 'blk_32;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l42, ops::i32_mul(l44, 4i32)), 0u32)?;
                                            l45 = s_i32_0;
                                            'blk_34: {
                                                s_i32_4 = ops::i32_load(vm, 0, l45, 0u32)?;
                                                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l40, s_i32_1, host)?;
                                            }
                                            l44 = ops::i32_add(l44, 1i32);
                                            continue 'blk_33;
                                            break 'blk_33;
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l39, 12u32)?;
                                    l46 = s_i32_1;
                                    s_i32_4 = ops::i32_load(vm, 0, l39, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                                    l47 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l40, host)?;
                                    l48 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                                    l49 = s_i32_1;
                                    ops::i32_store(vm, 0, l49, 0u32, l46)?;
                                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                    ops::i32_store(vm, 0, l49, 8u32, l48)?;
                                    l50 = l49;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 20i32, host)?;
                                    l51 = s_i32_1;
                                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                                    ops::i32_store(vm, 0, l51, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l51, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l51, 16u32, l50)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l33, l51, host)?;
                                    l33 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l37 = ops::i32_add(l37, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 0i32, host)?;
                l52 = s_i32_0;
                l53 = 0i32;
                l54 = l7;
                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                l55 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                l56 = s_i32_0;
                l57 = 0i32;
                'blk_35: {
                    'blk_36: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l57, l56) != 0 {
                            break 'blk_35;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l55, ops::i32_mul(l57, 4i32)), 0u32)?;
                        l58 = s_i32_0;
                        'blk_37: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                            l59 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l59, 12i32, host)?;
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l59, 13i32, host)?;
                                }
                            }
                            'blk_39: {
                                if s_i32_0 != 0 {
                                    s_i32_3 = ops::i32_load(vm, 0, l58, 24u32)?;
                                    s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_3, 0i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_3, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 28u32)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    'blk_40: {
                                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                                            l61 = s_i32_2;
                                            l62 = l32;
                                            l63 = l33;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                                            l64 = s_i32_2;
                                            ops::i32_store(vm, 0, l64, 0u32, l61)?;
                                            ops::i32_store(vm, 0, l64, 4u32, l62)?;
                                            ops::i32_store(vm, 0, l64, 8u32, l63)?;
                                            s_i32_3 = ops::i32_load(vm, 0, l58, 28u32)?;
                                            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_3, 0i64, host)?;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l64, s_i32_3, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l65 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l65, 0u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                                            'blk_41: {
                                                if s_i32_0 != 0 {
                                                    l53 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    s_i32_1 = ops::i32_load(vm, 0, l58, 12u32)?;
                                    l66 = s_i32_1;
                                    l67 = l60;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                    l68 = s_i32_1;
                                    ops::i32_store(vm, 0, l68, 0u32, l66)?;
                                    ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                    l69 = l68;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 20i32, host)?;
                                    l70 = s_i32_1;
                                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                    ops::i32_store(vm, 0, l70, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l70, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l70, 16u32, l69)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l32, l70, host)?;
                                    l32 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 0i32, host)?;
                                    l52 = s_i32_0;
                                } else {
                                    s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    l71 = s_i32_2;
                                    l72 = l32;
                                    l73 = l33;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                                    l74 = s_i32_2;
                                    ops::i32_store(vm, 0, l74, 0u32, l71)?;
                                    ops::i32_store(vm, 0, l74, 4u32, l72)?;
                                    ops::i32_store(vm, 0, l74, 8u32, l73)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l74, l58, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l75 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                                    'blk_42: {
                                        if s_i32_0 != 0 {
                                            l53 = 1i32;
                                        } else {
                                        }
                                    }
                                    l52 = l75;
                                }
                            }
                        }
                        l57 = ops::i32_add(l57, 1i32);
                        continue 'blk_36;
                        break 'blk_36;
                    }
                }
                'blk_43: {
                    if l53 != 0 {
                        let __t22 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t22);
                    } else {
                        l76 = l52;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l76));
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 18i32, host)?;
        'blk_44: {
            if s_i32_0 != 0 {
                vm.deduct_1(host)?;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l77 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 1i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l78 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 2i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l79 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_45: {
                    if s_i32_0 != 0 {
                        let __t23 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t23);
                    } else {
                    }
                }
                let __t24 = l78;
                let __t25 = l79;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 16usize, __t24, __t25);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 19i32, host)?;
        'blk_46: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 20i32, host)?;
            }
        }
        vm.deduct_1(host)?;
        'blk_47: {
            if s_i32_0 != 0 {
                let __t26 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t26);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, 21i32, host)?;
        'blk_48: {
            if s_i32_0 != 0 {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l4, 23i32, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_49: {
            if s_i32_0 != 0 {
                let __t27 = 1i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t27);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 24i32, host)?;
        'blk_50: {
            if s_i32_0 != 0 {
                let __t28 = 0i32;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t28);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 25i32, host)?;
        'blk_51: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l80 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_52: {
                    if s_i32_0 != 0 {
                        let __t29 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t29);
                    } else {
                    }
                }
                'blk_53: {
                    if ops::i32_eq(l5, 2524i32) != 0 {
                        l81 = l80;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l81));
                    } else {
                    }
                }
                'blk_54: {
                    if ops::i32_ge_u(l5, 2529i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2531i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_55: {
                    if s_i32_0 != 0 {
                        let __t30 = 5i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t30);
                    } else {
                    }
                }
                'blk_56: {
                    if ops::i32_eq(l5, 2532i32) != 0 {
                        let __t31 = 2i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t31);
                    } else {
                    }
                }
                'blk_57: {
                    if ops::i32_eq(l5, 2543i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l5, 2572i32);
                    }
                }
                'blk_58: {
                    if s_i32_0 != 0 {
                        let __t32 = 7i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t32);
                    } else {
                    }
                }
                'blk_59: {
                    if ops::i32_eq(l5, 2559i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
                        'blk_60: {
                            if s_i32_0 != 0 {
                                let __t33 = 20i32;
                                let __t34 = l80;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t33, __t34);
                            } else {
                                s_i32_0 = l80;
                            }
                        }
                        l82 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l82));
                    } else {
                    }
                }
                'blk_61: {
                    if ops::i32_ge_u(l5, 2566i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2569i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_62: {
                    if s_i32_0 != 0 {
                        let __t35 = 2i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t35);
                    } else {
                    }
                }
                'blk_63: {
                    if ops::i32_eq(l5, 2585i32) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l80, 8u32)?;
                        s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_1, 0i64, host)?;
                        let __t36 = 16i32;
                        let __t37 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t36, __t37);
                    } else {
                    }
                }
                'blk_64: {
                    if ops::i32_eq(l5, 2610i32) != 0 {
                        let __t38 = 12i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t38);
                    } else {
                    }
                }
                'blk_65: {
                    if ops::i32_eq(l5, 2611i32) != 0 {
                        let __t39 = 9i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t39);
                    } else {
                    }
                }
                'blk_66: {
                    if ops::i32_eq(l5, 2612i32) != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 13i32, host)?;
                        let __t40 = 20i32;
                        let __t41 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t40, __t41);
                    } else {
                    }
                }
                'blk_67: {
                    if ops::i32_eq(l5, 2613i32) != 0 {
                        let __t42 = 14i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t42);
                    } else {
                    }
                }
                'blk_68: {
                    if ops::i32_eq(l5, 2616i32) != 0 {
                        let __t43 = 20i32;
                        let __t44 = l80;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t43, __t44);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 26i32, host)?;
        'blk_69: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l83 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 1i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l84 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_70: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_71: {
                    if s_i32_0 != 0 {
                        let __t45 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t45);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_72: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l84;
                    } else {
                        s_i32_0 = l83;
                    }
                }
                l85 = s_i32_0;
                'blk_73: {
                    if ops::i32_ge_u(l5, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_74: {
                    if s_i32_0 != 0 {
                        l86 = l85;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                    } else {
                    }
                }
                'blk_75: {
                    if ops::i32_ge_u(l5, 2527i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2528i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_76: {
                    if s_i32_0 != 0 {
                        l87 = l83;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l87));
                    } else {
                    }
                }
                'blk_77: {
                    if ops::i32_ge_u(l5, 2533i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2540i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_78: {
                    if s_i32_0 != 0 {
                        let __t46 = 2i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t46);
                    } else {
                    }
                }
                'blk_79: {
                    if ops::i32_eq(l5, 2546i32) != 0 {
                        l88 = l85;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l88));
                    } else {
                    }
                }
                'blk_80: {
                    if ops::i32_ge_u(l5, 2553i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2555i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_81: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l85, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
                        'blk_82: {
                            if s_i32_0 != 0 {
                                let __t47 = 20i32;
                                let __t48 = l85;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t47, __t48);
                            } else {
                                s_i32_0 = l85;
                            }
                        }
                        l89 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l89));
                    } else {
                    }
                }
                'blk_83: {
                    if ops::i32_ge_u(l5, 2556i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l5, 2558i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_84: {
                    if s_i32_0 != 0 {
                        let __t49 = 20i32;
                        let __t50 = l85;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t49, __t50);
                    } else {
                    }
                }
                'blk_85: {
                    if ops::i32_ge_u(l5, 2560i32) != 0 {
                        vm.deduct_1(host)?;
                        s_i32_0 = ops::i32_le_u(l5, 2561i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_86: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        let __t51 = 20i32;
                        let __t52 = l83;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t51, __t52);
                    } else {
                    }
                }
                vm.deduct_1(host)?;
                'blk_87: {
                    if ops::i32_eq(l5, 2563i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_88: {
                            if s_i32_0 != 0 {
                                let __t53 = 1i32;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t53);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 13i32, host)?;
                        'blk_89: {
                            if s_i32_0 != 0 {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                let __t54 = 19i32;
                                let __t55 = s_i32_1;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t54, __t55);
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l83, 8u32)?;
                        s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_1, 0i64, host)?;
                        let __t56 = 19i32;
                        let __t57 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t56, __t57);
                    } else {
                    }
                }
                'blk_90: {
                    if ops::i32_eq(l5, 2570i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_91: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l84;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l83, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
                            }
                        }
                        l90 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l90));
                    } else {
                    }
                }
                'blk_92: {
                    if ops::i32_eq(l5, 2571i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_93: {
                            if s_i32_0 != 0 {
                                let __t58 = 1i32;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t58);
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l83, 8u32)?;
                                s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_1, 0i64, host)?;
                                let __t59 = 20i32;
                                let __t60 = s_i32_1;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t59, __t60);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                'blk_94: {
                    if ops::i32_eq(l5, 2581i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_95: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            }
                        }
                        'blk_96: {
                            if s_i32_0 != 0 {
                                let __t61 = 1i32;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t61);
                            } else {
                                let __t62 = 17i32;
                                let __t63 = l83;
                                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t62, __t63);
                            }
                        }
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                'blk_97: {
                    if ops::i32_eq(l5, 2582i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l5, 2583i32);
                    }
                }
                'blk_98: {
                    if s_i32_0 != 0 {
                        let __t64 = 0i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t64);
                    } else {
                    }
                }
                'blk_99: {
                    if ops::i32_eq(l5, 2609i32) != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 11i32, host)?;
                        let __t65 = 20i32;
                        let __t66 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t65, __t66);
                    } else {
                    }
                }
                'blk_100: {
                    if ops::i32_eq(l5, 2614i32) != 0 {
                        let __t67 = 16i32;
                        let __t68 = l85;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t67, __t68);
                    } else {
                    }
                }
                'blk_101: {
                    if ops::i32_eq(l5, 2615i32) != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                        'blk_102: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l84, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
                            } else {
                                s_i32_0 = l83;
                            }
                        }
                        l91 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l91));
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 27i32, host)?;
        'blk_103: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l92 = s_i32_0;
                'blk_104: {
                    if ops::i32_eq(l5, 2564i32) != 0 {
                        let __t69 = 19i32;
                        let __t70 = l92;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t69, __t70);
                    } else {
                    }
                }
                'blk_105: {
                    if ops::i32_eq(l5, 2565i32) != 0 {
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 0i32, host)?;
                        let __t71 = 20i32;
                        let __t72 = s_i32_1;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t71, __t72);
                    } else {
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 28i32, host)?;
        'blk_106: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l93 = s_i32_0;
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_3, host)?;
                l94 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l93, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_107: {
                    if s_i32_0 != 0 {
                        let __t73 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t73);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l93, l94, host)?;
                'blk_108: {
                    if s_i32_0 != 0 {
                        s_i32_0 = l94;
                    } else {
                        let __t74 = 20i32;
                        let __t75 = l94;
                        return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t74, __t75);
                    }
                }
                l95 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l95));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 29i32, host)?;
        'blk_109: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l0, l1, 1i32, s_i32_3, host)?;
                l96 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 22i32, host)?;
                'blk_110: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l97 = 22i32;
                s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                l98 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                l99 = s_i32_0;
                ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                l100 = l99;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                l101 = s_i32_0;
                ops::i32_store8(vm, 0, l101, 0u32, l97)?;
                vm.deduct_1(host)?;
                ops::i32_store(vm, 0, l101, 4u32, l98)?;
                ops::i32_store(vm, 0, l101, 8u32, l100)?;
                l102 = l101;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l102));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 30i32, host)?;
        'blk_111: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l103 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l103, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_112: {
                    if s_i32_0 != 0 {
                        let __t76 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t76);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l103, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 22i32, host)?;
                'blk_113: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l103, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                l104 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l104, 16u32)?;
                l105 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                l106 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
                l107 = s_i32_0;
                l108 = 0i32;
                vm.deduct_1(host)?;
                'blk_114: {
                    'blk_115: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l108, l107) != 0 {
                            break 'blk_114;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l106, ops::i32_mul(l108, 4i32)), 0u32)?;
                        l109 = s_i32_0;
                        'blk_116: {
                            s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, s_i32_0, s_i32_1, host)?;
                            'blk_117: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                                    l110 = s_i32_0;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l110));
                                } else {
                                }
                            }
                        }
                        l108 = ops::i32_add(l108, 1i32);
                        continue 'blk_115;
                        break 'blk_115;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 31i32, host)?;
        'blk_118: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                let __t77 = l0;
                let __t78 = l1;
                let __t79 = l2;
                let __t80 = s_i32_3;
                l0 = __t77;
                l1 = __t78;
                l2 = __t79;
                l3 = __t80;
                continue 'self_tail;
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 32i32, host)?;
        'blk_119: {
            if s_i32_0 != 0 {
                s_i32_3 = ops::i32_load(vm, 0, l3, 20u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l0, l1, 1i32, s_i32_3, host)?;
                l111 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 24i32, host)?;
                'blk_120: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                l112 = 24i32;
                s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
                l113 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                l114 = s_i32_0;
                vm.deduct_1(host)?;
                ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                l115 = l114;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                l116 = s_i32_0;
                ops::i32_store8(vm, 0, l116, 0u32, l112)?;
                ops::i32_store(vm, 0, l116, 4u32, l113)?;
                ops::i32_store(vm, 0, l116, 8u32, l115)?;
                l117 = l116;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l117));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 33i32, host)?;
        'blk_121: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 34i32, host)?;
            }
        }
        'blk_122: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t81 = 19i32;
                let __t82 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t81, __t82);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 35i32, host)?;
        'blk_123: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 36i32, host)?;
            }
        }
        vm.deduct_1(host)?;
        'blk_124: {
            if s_i32_0 != 0 {
                s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                let __t83 = 20i32;
                let __t84 = s_i32_1;
                return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t83, __t84);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 37i32, host)?;
        'blk_125: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l6, 0i64, host)?;
                let __t85 = l0;
                let __t86 = l1;
                let __t87 = 1i32;
                let __t88 = s_i32_3;
                return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 6usize, __t85, __t86, __t87, __t88);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 38i32, host)?;
        'blk_126: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l118 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_127: {
                    if s_i32_0 != 0 {
                        let __t89 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t89);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l118, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 23i32, host)?;
                'blk_128: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l118, 4u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
                l119 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l119, 5u32)?;
                'blk_129: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l119, 0u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
                        s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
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
                s_i32_0 = ops::i32_load(vm, 0, l119, 16u32)?;
                l120 = s_i32_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 39i32, host)?;
        'blk_131: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l121 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_132: {
                    if s_i32_0 != 0 {
                        let __t90 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t90);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
                l122 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                'blk_133: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_0 = ops::i32_eq(l5, 0i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_134: {
                    if s_i32_0 != 0 {
                        let __t91 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t91);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 1i32, host)?;
                l123 = s_i32_0;
                l124 = l122;
                s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                l125 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                l126 = s_i32_0;
                l127 = 0i32;
                'blk_135: {
                    'blk_136: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l127, l126) != 0 {
                            break 'blk_135;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l125, ops::i32_mul(l127, 4i32)), 0u32)?;
                        l128 = s_i32_0;
                        'blk_137: {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
                            l129 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
                            'blk_138: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l128, 12u32)?;
                                    l130 = s_i32_1;
                                    s_i32_4 = ops::i32_load(vm, 0, l128, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l0, l1, 1i32, s_i32_4, host)?;
                                    l131 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                    l132 = s_i32_1;
                                    ops::i32_store(vm, 0, l132, 0u32, l130)?;
                                    ops::i32_store(vm, 0, l132, 4u32, l131)?;
                                    l133 = l132;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 20i32, host)?;
                                    l134 = s_i32_1;
                                    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                                    ops::i32_store(vm, 0, l134, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l134, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l134, 16u32, l133)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l129, l134, host)?;
                                    l129 = s_i32_0;
                                } else {
                                }
                            }
                            s_i32_2 = ops::i32_load(vm, 0, l2, 0u32)?;
                            l135 = s_i32_2;
                            l136 = l129;
                            s_i32_2 = ops::i32_load(vm, 0, l2, 8u32)?;
                            l137 = s_i32_2;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
                            l138 = s_i32_2;
                            ops::i32_store(vm, 0, l138, 0u32, l135)?;
                            ops::i32_store(vm, 0, l138, 4u32, l136)?;
                            ops::i32_store(vm, 0, l138, 8u32, l137)?;
                            s_i32_3 = ops::i32_load(vm, 0, l128, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l138, s_i32_3, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l139 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l123, l139, host)?;
                            l123 = s_i32_0;
                        }
                        l127 = ops::i32_add(l127, 1i32);
                        continue 'blk_136;
                        break 'blk_136;
                    }
                }
                'blk_139: {
                    if ops::i32_eq(l5, 1i32) != 0 {
                        s_i32_4 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 1i64, host)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_4, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l123, s_i32_1, host)?;
                        l123 = s_i32_0;
                    } else {
                    }
                }
                l140 = l123;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l140));
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, 40i32, host)?;
        'blk_140: {
            if s_i32_0 != 0 {
                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l7, 0i64, host)?;
                vm.enter_call()?;
                let __call_res = Self::f_dfe71ad71480(vm, dispatch, g_map, c_map, l0, l1, l2, s_i32_3, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                l141 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                'blk_141: {
                    if s_i32_0 != 0 {
                        let __t92 = 1i32;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t92);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
                'blk_142: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
                    }
                }
                'blk_143: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l141, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, host)?;
                        l142 = s_i32_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l142));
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
    pub fn f_dfe71ad71480(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_dfe71ad71480_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a30547cd5538(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 3i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 203i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 4i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = 208i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 5i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l3 = 207i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 6i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 210i32;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 7i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l5 = 209i32;
            return Ok(l5);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_23b88098f7d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 3i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l1 = 8i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 4i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 5i32, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l2 = 32i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 6i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, 7i32, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l3 = 64i32;
            return Ok(l3);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_031e795b1926(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 4i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 2147483648i64, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 208i32, 1i32, s_i32_3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 6i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, i64::MIN, 0i64, host)?;
            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, 210i32, 1i32, s_i32_3, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_c44a21b31e3f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 1i64, 0i64, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_1, 1i32, s_i32_3, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_6f156aae567d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2202i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, 203i32, 0i64, host)?;
    let __t0 = l0;
    let __t1 = 2216i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_6f156aae567d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_6f156aae567d_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e0e17e83b15e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 2usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, s_i32_1, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, 203i32, ops::i64_extend_i32_u(ops::i32_and(l2, 255i32)), host)?;
    let __t0 = l0;
    let __t1 = 2216i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_e0e17e83b15e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_e0e17e83b15e_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_59d298e90968_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2202i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
    let __t0 = l0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_59d298e90968(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_59d298e90968_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7bfc2c7debb1_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2211i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l12, host)?;
    let __t0 = l0;
    let __t1 = 2212i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_7bfc2c7debb1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_7bfc2c7debb1_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a2c30a2bae54_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
    let mut l13: i32 = p13;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2211i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l12, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l13, host)?;
    let __t0 = l0;
    let __t1 = 2212i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_a2c30a2bae54(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_a2c30a2bae54_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8591e361d0a4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = p11;
    let mut l12: i32 = p12;
    let mut l13: i32 = p13;
    let mut l14: i32 = p14;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2211i32, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l12, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l13, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l6, l7, l8, l2, l3, l1, l9, l10, l11, l14, host)?;
    let __t0 = l0;
    let __t1 = 2212i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_8591e361d0a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, p14: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_8591e361d0a4_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, p13, p14, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fa3927e9843b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 5i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 11i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 24i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 33i32, host)?;
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 6i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 7i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 8i32, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 9i32, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 30i32, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 32i32, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, 34i32, host)?;
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 38i32, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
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
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
                    l8 = s_i32_0;
                    'blk_15: {
                        vm.enter_call()?;
                        let __call_res = Self::f_fa3927e9843b(vm, dispatch, g_map, c_map, l8, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        'blk_16: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l9 = 0i32;
                                return Ok(l9);
                            } else {
                            }
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            l10 = 1i32;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, 29i32, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
                    l15 = s_i32_0;
                    'blk_20: {
                        s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_fa3927e9843b(vm, dispatch, g_map, c_map, s_i32_0, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        'blk_21: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l16 = 0i32;
                                return Ok(l16);
                            } else {
                            }
                        }
                    }
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            l17 = 1i32;
            return Ok(l17);
        } else {
        }
    }
    l18 = 0i32;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_d65cb2730dbe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = ops::i32_and(l4, 65535i32);
    l7 = ops::i32_ne(ops::i32_and(l4, 65536i32), 0i32);
    'blk_1: {
        if ops::i32_eq(l6, 199i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l5, host)?;
            l8 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l3, l1, l2, 3i32, 8589982082i64, host)?;
            s_i32_1 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 207i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l11) != 0 {
                        break 'blk_2;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
                    l13 = s_i32_0;
                    'blk_4: {
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 207i32, ops::i64_extend_i32_u(l13), host)?;
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2579i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l15 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 0u32)?;
    l16 = s_i64_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l17 = s_i64_0;
    'blk_6: {
        if ops::i32_eq(l6, 211i32) != 0 {
            'blk_7: {
                if l7 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l3, l1, l2, 2i32, 8589980643i64, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 209i32, l16, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 209i32, l17, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l6, 212i32) != 0 {
            'blk_9: {
                if l7 != 0 {
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, 0i64, i64::MIN, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l15, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, -1i64, 9223372036854775807i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l15, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            l18 = l16;
            l19 = l17;
            'blk_12: {
                if l7 != 0 {
                    'blk_13: {
                        if ops::i64_ne(l16, 0i64) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i64_ne(l17, 0i64);
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l20 = ops::i64_add(ops::i64_xor(l16, -1i64), 1i64);
                    s_i64_0 = ops::i64_xor(l17, -1i64);
                    'blk_15: {
                        if ops::i64_eq(l20, 0i64) != 0 {
                            s_i64_1 = 1i64;
                        } else {
                            s_i64_1 = 0i64;
                        }
                    }
                    l21 = ops::i64_add(s_i64_0, s_i64_1);
                    l18 = l20;
                    l19 = l21;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 3usize, l0, l3, l1, l2, 1i32, 8589980642i64, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 209i32, l18, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 6usize, l0, 209i32, l19, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_16: {
        if ops::i64_ne(l17, 0i64) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_17: {
        if ops::i32_eq(l6, 203i32) != 0 {
            'blk_18: {
                if l7 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i64_gt_u(l16, 255i64);
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    'blk_20: {
        if ops::i32_eq(l6, 207i32) != 0 {
            'blk_21: {
                if l7 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i64_gt_u(l16, 4294967295i64);
                }
            }
            'blk_22: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    'blk_23: {
        if ops::i32_eq(l6, 209i32) != 0 {
            'blk_24: {
                if l7 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l6, 208i32) != 0 {
            'blk_26: {
                if l7 != 0 {
                    'blk_27: {
                        if ops::i64_gt_u(l16, 2147483648i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    'blk_28: {
                        if ops::i64_gt_u(l16, 2147483647i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    'blk_29: {
        if ops::i32_eq(l6, 210i32) != 0 {
            'blk_30: {
                if l7 != 0 {
                    'blk_31: {
                        if ops::i64_gt_u(l16, i64::MIN) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    'blk_32: {
                        if ops::i64_gt_u(l16, 9223372036854775807i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l6, l7, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, s_i32_1, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_c511a81c728b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l10, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 13i32, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 16i32, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 16i32, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 13i32, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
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
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l11, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, 7i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, 7i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2541i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, s_i32_1, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 3i32, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980697i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980694i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 5i32, host)?;
                                    'blk_15: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980696i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589980693i64;
                                                } else {
                                                    s_i64_0 = 8589980695i64;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l15 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, l15, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 3i32, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980751i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 5i32, host)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980750i64;
                                } else {
                                    s_i64_0 = 8589980749i64;
                                }
                            }
                        }
                    }
                    l16 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l16, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 10i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 3i32, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982095i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
                            'blk_22: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982099i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 5i32, host)?;
                                    'blk_23: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982094i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982098i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 7i32, host)?;
                                                    'blk_25: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982093i64;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
                                                            'blk_26: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 8589982097i64;
                                                                } else {
                                                                    s_i64_0 = 8589982096i64;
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
                    l17 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, l17, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 11i32, host)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 3i32, host)?;
                    'blk_28: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982154i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982155i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 5i32, host)?;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982156i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                                            'blk_31: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982157i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 7i32, host)?;
                                                    'blk_32: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982158i64;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
                                                            'blk_33: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 8589982159i64;
                                                                } else {
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 9i32, host)?;
                                                                    'blk_34: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i64_0 = 8589982160i64;
                                                                        } else {
                                                                            s_i64_0 = 8589982153i64;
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
                    l18 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, l18, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
    'blk_35: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980758i64;
                } else {
                    s_i64_0 = 8589980757i64;
                }
            }
            l19 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l19, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 9i32, host)?;
    'blk_39: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
            'blk_40: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, 8589980698i64, l1, l2, l3, l7, l8, l9, l10, host)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980752i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980753i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980754i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                    'blk_44: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980755i64;
                                        } else {
                                            s_i64_0 = 8589980756i64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l20 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l20, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
    'blk_45: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
            'blk_46: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980699i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980700i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                            'blk_48: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589980701i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                                    'blk_49: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589980702i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                            'blk_50: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589980703i64;
                                                } else {
                                                    s_i64_0 = 8589980704i64;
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
            l21 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, l21, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 10i32, host)?;
    'blk_51: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
            'blk_52: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589982101i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
                    'blk_53: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982102i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                            'blk_54: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982103i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                    'blk_55: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982104i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                                            'blk_56: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982105i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                                    'blk_57: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982106i64;
                                                        } else {
                                                            s_i64_0 = 8589982107i64;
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
            l22 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, l22, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 11i32, host)?;
    'blk_58: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 10i32, host)?;
            'blk_59: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589982161i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 9i32, host)?;
                    'blk_60: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589982162i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 8i32, host)?;
                            'blk_61: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 8589982163i64;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                                    'blk_62: {
                                        if s_i32_0 != 0 {
                                            s_i64_0 = 8589982164i64;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 6i32, host)?;
                                            'blk_63: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 8589982165i64;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                                                    'blk_64: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_0 = 8589982166i64;
                                                        } else {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                                                            'blk_65: {
                                                                if s_i32_0 != 0 {
                                                                    s_i64_0 = 8589982167i64;
                                                                } else {
                                                                    s_i64_0 = 8589982168i64;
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
            l23 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, l23, l1, l2, l3, l7, l8, l9, l10, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l9, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
    l26 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l25, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l24, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 4usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l10, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l13, host)?;
    'blk_66: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
            'blk_67: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 7i32, host)?;
                }
            }
            'blk_68: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2540i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l25, 0i64, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
                    'blk_69: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2533i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2540i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l25, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2538i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l25, 255i64, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2533i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2540i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
                            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, 2147483648i64, 0i64, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, 210i32, 1i32, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2538i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, 210i32, 2147483647i64, host)?;
                        }
                    }
                }
            }
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 3i32, host)?;
            'blk_70: {
                if s_i32_0 != 0 {
                    s_i64_0 = 255i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 4i32, host)?;
                    'blk_71: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 2147483647i64;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l14, 5i32, host)?;
                            'blk_72: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 4294967295i64;
                                } else {
                                    s_i64_0 = 9223372036854775807i64;
                                }
                            }
                        }
                    }
                }
            }
            l27 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, l25, l27, host)?;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
    dispatch.call_p_i32_i64_ret_void(vm, c_map, 18usize, l0, 3i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l0, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2541i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l0, l24, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l0, l26, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 14usize, l0, 203i32, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l14, 0i32, host)?;
    let __t0 = l0;
    let __t1 = 2214i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_c511a81c728b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_c511a81c728b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_99e64eee5d68(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_2: {
        if ops::i32_eq(l10, 2532i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_3: {
                if ops::i32_eq(l10, 2543i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 2585i32);
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eq(l10, 2524i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_6: {
                if ops::i32_ge_u(l10, 2529i32) != 0 {
                    s_i32_0 = ops::i32_le_u(l10, 2531i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, 7i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    'blk_10: {
                        if ops::i32_eq(l10, 2524i32) != 0 {
                            s_i64_0 = 8589980730i64;
                        } else {
                            'blk_11: {
                                if ops::i32_eq(l10, 2529i32) != 0 {
                                    s_i64_0 = 8589980733i64;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l10, 2530i32) != 0 {
                                            s_i64_0 = 8589980734i64;
                                        } else {
                                            s_i64_0 = 8589980735i64;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l14 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, l14, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l10, 2524i32) != 0 {
                    s_i64_0 = 8589980779i64;
                } else {
                    'blk_14: {
                        if ops::i32_eq(l10, 2529i32) != 0 {
                            s_i64_0 = 8589980786i64;
                        } else {
                            'blk_15: {
                                if ops::i32_eq(l10, 2530i32) != 0 {
                                    s_i64_0 = 8589980787i64;
                                } else {
                                    s_i64_0 = 8589980788i64;
                                }
                            }
                        }
                    }
                }
            }
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 2i32, l15, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_16: {
        if ops::i32_eq(l10, 2559i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 4i32, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 6i32, host)?;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l9, host)?;
                    l16 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2535i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, l13, host)?;
                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l13, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2517i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l0, l16, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 16usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 8i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 1i32, 8589980716i64, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, 10i32, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 3i32, 8589982117i64, l1, l2, l3, l7, l8, l9, l11, host)?;
                    return Ok(());
                } else {
                }
            }
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 4i32, 8589982169i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_21: {
        if ops::i32_eq(l10, 2566i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2568i32);
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_23: {
        if ops::i32_eq(l10, 2567i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2569i32);
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2532i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_25: {
        if ops::i32_eq(l10, 2572i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 5i32, 8589982134i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_26: {
        if ops::i32_eq(l10, 2610i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 6i32, 8589984708i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_27: {
        if ops::i32_eq(l10, 2611i32) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 6i32, 8589982142i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_28: {
        if ops::i32_eq(l10, 2612i32) != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 5i32, 8589982135i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_29: {
        if ops::i32_eq(l10, 2613i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 5i32, 8589982136i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_30: {
        if ops::i32_eq(l10, 2616i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l6, l4, l5, 5i32, 8589992731i64, l1, l2, l3, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_0360b08fd203(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l12: i32 = p12;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i64_5: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l10, 2533i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l10, 2534i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l10, 2535i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_4: {
                                if ops::i32_eq(l10, 2536i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_5: {
                                        if ops::i32_eq(l10, 2546i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_6: {
                                                if ops::i32_ge_u(l10, 2581i32) != 0 {
                                                    s_i32_0 = ops::i32_le_u(l10, 2583i32);
                                                } else {
                                                    s_i32_0 = 0i32;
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
    'blk_7: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, l3, l11, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 3usize, l1, l2, l3, l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 1i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, 1i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 17i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                    l17 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
                    return Ok(());
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_12: {
        if ops::i32_ge_u(l10, 2518i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2523i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    'blk_16: {
                        if ops::i32_eq(l10, 2518i32) != 0 {
                            s_i64_0 = 8589980711i64;
                        } else {
                            'blk_17: {
                                if ops::i32_eq(l10, 2519i32) != 0 {
                                    s_i64_0 = 8589980712i64;
                                } else {
                                    'blk_18: {
                                        if ops::i32_eq(l10, 2520i32) != 0 {
                                            s_i64_0 = 8589980713i64;
                                        } else {
                                            'blk_19: {
                                                if ops::i32_eq(l10, 2521i32) != 0 {
                                                    s_i64_0 = 8589980727i64;
                                                } else {
                                                    'blk_20: {
                                                        if ops::i32_eq(l10, 2522i32) != 0 {
                                                            s_i64_0 = 8589980728i64;
                                                        } else {
                                                            s_i64_0 = 8589980729i64;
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
                    l18 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, l18, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_21: {
                if ops::i32_eq(l10, 2518i32) != 0 {
                    s_i64_0 = 8589980765i64;
                } else {
                    'blk_22: {
                        if ops::i32_eq(l10, 2519i32) != 0 {
                            s_i64_0 = 8589980766i64;
                        } else {
                            'blk_23: {
                                if ops::i32_eq(l10, 2520i32) != 0 {
                                    s_i64_0 = 8589980768i64;
                                } else {
                                    vm.deduct_1(host)?;
                                    'blk_24: {
                                        if ops::i32_eq(l10, 2521i32) != 0 {
                                            s_i64_0 = 8589980776i64;
                                        } else {
                                            'blk_25: {
                                                if ops::i32_eq(l10, 2522i32) != 0 {
                                                    s_i64_0 = 8589980777i64;
                                                } else {
                                                    s_i64_0 = 8589980778i64;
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
            l19 = s_i64_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l19, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_26: {
        if ops::i32_eq(l10, 2527i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2528i32);
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_29: {
                if ops::i32_eq(l10, 2527i32) != 0 {
                    s_i64_0 = 8589980784i64;
                } else {
                    s_i64_0 = 8589980785i64;
                }
            }
            l20 = s_i64_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l20, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_30: {
        if ops::i32_ge_u(l10, 2537i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2540i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l15, 7i32, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, l10, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l10, 2537i32, host)?;
            l21 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_33: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980707i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980761i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 10i32, host)?;
            'blk_35: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982113i64, l21, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982177i64, l21, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_36: {
        if ops::i32_ge_u(l10, 2553i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2555i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l10, 2553i32, host)?;
            l22 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 10i32, host)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982122i64, l22, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 11i32, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589982170i64, l22, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_40: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980721i64, l22, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    s_i64_5 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, 8589980773i64, l22, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            'blk_42: {
                if ops::i32_eq(l10, 2555i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 6i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_43: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2211i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, l6, l4, l5, 1i32, 8589980700i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2211i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 12usize, l0, l6, l4, l5, 1i32, 8589980723i64, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l6, l4, l5, 1i32, 8589980693i64, l1, l2, l3, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2212i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 1i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2212i32, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l15, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l24, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l25, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l15, host)?;
            'blk_44: {
                if s_i32_0 != 0 {
                    'blk_45: {
                        if ops::i32_eq(l10, 2553i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l10, 2554i32);
                        }
                    }
                    'blk_46: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                            l26 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l26, host)?;
                            s_i32_0 = l0;
                            'blk_47: {
                                if ops::i32_eq(l10, 2553i32) != 0 {
                                    s_i32_1 = 2518i32;
                                } else {
                                    s_i32_1 = 2519i32;
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2537i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2521i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2523i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                            s_i32_0 = l0;
                            'blk_48: {
                                if ops::i32_eq(l10, 2553i32) != 0 {
                                    s_i32_1 = l26;
                                } else {
                                    s_i32_1 = l25;
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, s_i32_0, s_i32_1, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2523i32, host)?;
                            s_i32_0 = l0;
                            'blk_49: {
                                if ops::i32_eq(l10, 2553i32) != 0 {
                                    s_i32_1 = l25;
                                } else {
                                    s_i32_1 = l24;
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, s_i32_0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l26, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, l23, 0i64, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l0, l15, l26, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                            l27 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 210i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l27, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2514i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 210i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 210i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2533i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l27, host)?;
                            vm.deduct_1(host)?;
                            s_i32_3 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 22usize, 2147483648i64, 0i64, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 23usize, 210i32, 1i32, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l0, s_i32_1, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2538i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l27, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 210i32, 2147483647i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l27, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 208i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                        }
                    }
                } else {
                    'blk_50: {
                        if ops::i32_eq(l10, 2553i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                            l28 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l28, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2518i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l28, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 21usize, l0, l15, l28, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                        } else {
                            'blk_51: {
                                if ops::i32_eq(l10, 2554i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2519i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 7i32, host)?;
                                    'blk_52: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2538i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                                            vm.deduct_1(host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2515i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, -1i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2520i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                                            l29 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 3i32, host)?;
                                            'blk_53: {
                                                if s_i32_0 != 0 {
                                                    s_i64_0 = 255i64;
                                                } else {
                                                    s_i64_0 = 4294967295i64;
                                                }
                                            }
                                            l30 = s_i64_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l29, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2514i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l24, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l25, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2538i32, host)?;
                                            vm.deduct_1(host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l29, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, l30, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2541i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l29, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l23, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_54: {
        if ops::i32_ge_u(l10, 2556i32) != 0 {
            s_i32_0 = ops::i32_le_u(l10, 2558i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_55: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 11i32, host)?;
            'blk_56: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, 8589982173i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 10i32, host)?;
            'blk_57: {
                if s_i32_0 != 0 {
                    'blk_58: {
                        if ops::i32_eq(l10, 2556i32) != 0 {
                            s_i64_0 = 8589982127i64;
                        } else {
                            'blk_59: {
                                if ops::i32_eq(l10, 2557i32) != 0 {
                                    s_i64_0 = 8589982129i64;
                                } else {
                                    s_i64_0 = 8589982128i64;
                                }
                            }
                        }
                    }
                    l31 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 3i32, l31, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_60: {
                if s_i32_0 != 0 {
                    'blk_61: {
                        if ops::i32_eq(l10, 2556i32) != 0 {
                            s_i64_0 = 8589980724i64;
                        } else {
                            'blk_62: {
                                if ops::i32_eq(l10, 2557i32) != 0 {
                                    s_i64_0 = 8589980726i64;
                                } else {
                                    s_i64_0 = 8589980725i64;
                                }
                            }
                        }
                    }
                    l32 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 1i32, l32, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_63: {
                if s_i32_0 != 0 {
                    'blk_64: {
                        if ops::i32_eq(l10, 2556i32) != 0 {
                            s_i64_0 = 8589980792i64;
                        } else {
                            s_i64_0 = 8589980793i64;
                        }
                    }
                    l33 = s_i64_0;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 2i32, l33, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l15, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l36 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l34, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l35, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l34, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l36, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, l34, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 1i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l15, host)?;
            'blk_65: {
                if s_i32_0 != 0 {
                    'blk_66: {
                        if ops::i32_eq(l10, 2556i32) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2533i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l35, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 26usize, l0, l15, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 27usize, l0, l15, host)?;
                            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2515i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l35, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 27usize, l0, l15, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, l34, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                            'blk_67: {
                                if ops::i32_eq(l10, 2558i32) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2516i32, host)?;
                                    vm.deduct_1(host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l35, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                                    l37 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l34, host)?;
                                    vm.deduct_1(host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l37, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2516i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l35, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l37, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, l34, 0i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l37, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2539i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, l34, 0i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2518i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l37, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2519i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l37, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
                                }
                            }
                        }
                    }
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    s_i32_0 = l0;
                    'blk_68: {
                        if ops::i32_eq(l10, 2556i32) != 0 {
                            s_i32_1 = 2515i32;
                        } else {
                            s_i32_1 = 2516i32;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l35, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l36, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                }
            }
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_69: {
        if ops::i32_eq(l10, 2560i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l10, 2561i32);
        }
    }
    'blk_70: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 8i32, host)?;
            'blk_71: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i32_2 = l4;
                    s_i32_3 = l5;
                    s_i32_4 = 1i32;
                    'blk_72: {
                        if ops::i32_eq(l10, 2560i32) != 0 {
                            s_i64_5 = 8589980731i64;
                        } else {
                            s_i64_5 = 8589980732i64;
                        }
                    }
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 9i32, host)?;
            'blk_73: {
                if s_i32_0 != 0 {
                    s_i32_0 = l0;
                    s_i32_1 = l6;
                    s_i32_2 = l4;
                    s_i32_3 = l5;
                    s_i32_4 = 2i32;
                    'blk_74: {
                        if ops::i32_eq(l10, 2560i32) != 0 {
                            s_i64_5 = 8589980782i64;
                        } else {
                            s_i64_5 = 8589980783i64;
                        }
                    }
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i64_5, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l15, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l40 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, l38, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l39, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 207i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l40, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2540i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l40, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 28usize, l15, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 207i32, ops::i64_extend_i32_u(s_i32_2), host)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 20usize, l0, l15, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            s_i32_0 = l0;
            'blk_75: {
                if ops::i32_eq(l10, 2560i32) != 0 {
                    s_i32_1 = 2525i32;
                } else {
                    s_i32_1 = 2526i32;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l39, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l40, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_76: {
        if ops::i32_eq(l10, 2563i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 13i32, host)?;
            'blk_77: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 6i32, 8589982143i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, s_i32_0, 0i64, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l42 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 17i32, host)?;
            'blk_78: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_79: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2537i32, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2544i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l4, l5, l6, l7, l8, l41, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
                    l43 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l43, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2537i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l43, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2544i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l43, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l42, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l4, l5, l6, l7, l8, l41, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_80: {
        if ops::i32_eq(l10, 2570i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, s_i32_0, 0i64, host)?;
            l44 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l46 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l45, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l44, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l46, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l45, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l45, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l46, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_81: {
        if ops::i32_eq(l10, 2571i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, s_i32_0, 0i64, host)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l49 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l48, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 203i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l49, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l48, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l48, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 203i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 14usize, l0, 3i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l4, l5, l6, l7, l8, l47, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l49, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_82: {
        if ops::i32_eq(l10, 2609i32) != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 4i32, 8589982151i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_83: {
        if ops::i32_eq(l10, 2614i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 14i32, host)?;
            'blk_84: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 5i32, 8589982139i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 13i32, host)?;
            'blk_85: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 6i32, 8589982145i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    vm.deduct_1(host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l54 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l56 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l50, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2543i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l50, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l53, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2543i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2577i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l54, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2580i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 4i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2198i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2449i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2537i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l53, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2582i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l54, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2545i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2201i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2198i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l56, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2198i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2449i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2533i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l53, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2513i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l53, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2545i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l50, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2582i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l54, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2545i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l56, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2201i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l52, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2201i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l56, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2201i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l55, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2582i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l54, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2545i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l51, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l56, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l53, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2585i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l54, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_86: {
        if ops::i32_eq(l10, 2615i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 14i32, host)?;
            'blk_87: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 5i32, 8589982140i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, 13i32, host)?;
            'blk_88: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 9usize, l0, l6, l4, l5, 6i32, 8589982146i64, l1, l2, l3, l7, l8, l9, l11, l12, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, s_i32_0, 0i64, host)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l59 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l60 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
            l61 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l58, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l59, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2577i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l57, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l60, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2580i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l57, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 16i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2198i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2449i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2537i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2543i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l59, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2539i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 0i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2583i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l60, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l58, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2455i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2583i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l60, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2544i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l59, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2201i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2512i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l61, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 19usize, l0, 209i32, 1i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2585i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, l60, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_96cdc31491a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, p13: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l12: i32 = p12;
    let mut l13: i32 = p13;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l11, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l12, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, l3, l13, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l17 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l17, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l18 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l19 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l19, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l15, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l18, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_8: {
        if ops::i32_eq(l10, 2564i32) != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 13i32, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_i32_i32_i32_i64_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l0, l6, l4, l5, 6i32, 8589982144i64, l1, l2, l3, l7, l8, l9, l11, l12, l13, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l22 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 209i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2533i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2538i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2545i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l20, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l21, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l22, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 13usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    'blk_10: {
        if ops::i32_eq(l10, 2565i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, s_i32_0, 0i64, host)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 11i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l24, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l23, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l25, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2537i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2584i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l25, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 15usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 15usize, l0, 203i32, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
                    l26 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l14, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l26, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l11, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l0, 209i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l23, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l25, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l13, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2537i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2543i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l26, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2584i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l26, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l24, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l0, l25, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 15usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 11usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 15usize, l0, 203i32, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2216i32, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_0853b9f4a1b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l4 = l3;
                    return Ok(l4);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l3, 1i64, host)?;
            l3 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_fc1431ceb2a4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l12: i32 = p12;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_3 = ops::i32_load(vm, 0, l12, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
            l13 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l14 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l11, 12u32)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, 1i64, ops::i64_extend_i32_u(s_i32_1), host)?;
            l15 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l0, l1, l2, l4, l5, l6, l7, l8, l13, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, l14, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l10, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 8usize, l0, l15, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l16 = l14;
            l17 = l13;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
            l18 = s_i32_1;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 20i32, host)?;
            l20 = s_i32_1;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l20, 16u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l22 = s_i32_0;
            l23 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l22)?;
            ops::i32_store(vm, 0, l25, 4u32, l23)?;
            ops::i32_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            s_i32_10 = ops::i32_load(vm, 0, l12, 16u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l26, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
            let __t0 = l0;
            let __t1 = 2214i32;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 4usize, __t0, __t1);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_10 = ops::i32_load(vm, 0, l12, 16u32)?;
            let __t2 = l0;
            let __t3 = l1;
            let __t4 = l2;
            let __t5 = l3;
            let __t6 = l4;
            let __t7 = l5;
            let __t8 = l6;
            let __t9 = l7;
            let __t10 = l8;
            let __t11 = l9;
            let __t12 = s_i32_10;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(c_map, 11usize, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10, __t11, __t12);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_fc1431ceb2a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_fc1431ceb2a4_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, p12, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fb11afb39efe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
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
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i32_13: i32 = 0i32;
    let mut s_i32_14: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_ne(l12, 0i32), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_5 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, l5, l6, l12, s_i32_5, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l18 = s_i32_0;
            l19 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l19, l18) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                    l20 = s_i32_0;
                    'blk_7: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 0u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 8u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    }
                    l19 = ops::i32_add(l19, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 4i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l21 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 0u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 8u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 5i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 6i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            l22 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l25, l24) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        vm.enter_call()?;
                        let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l25 = ops::i32_add(l25, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 7i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l27 = 0i64;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    'blk_17: {
                        if ops::i64_gt_u(l27, 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                        } else {
                        }
                    }
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, l27, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2580i32, host)?;
            vm.deduct_1(host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2202i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_22: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l13, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 12i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2198i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_24: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 17i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            l29 = ops::i32_ne(l12, 0i32);
            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, l31, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2201i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 15i32, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
            l32 = s_i32_0;
            s_i32_3 = ops::i32_load(vm, 0, l3, 8u32)?;
            s_i32_11 = ops::i32_load(vm, 0, l32, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, s_i32_3, l4, l5, l6, l7, l8, l9, l32, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 16i32, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l33 = s_i32_0;
            l34 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l36 = s_i32_0;
            l37 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l37, l36) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                    l38 = s_i32_0;
                    'blk_33: {
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l38, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l33, s_i32_1, host)?;
                    }
                    l37 = ops::i32_add(l37, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l2, l3, l13, s_i32_4, host)?;
            l39 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2211i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l40), host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 16u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_36: {
                                if ops::i32_ne(l42, s_i32_1) != 0 {
                                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                    vm.deduct_1(host)?;
                                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l13, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_37: {
                                if ops::i32_eq(l42, s_i32_1) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l45, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                    'blk_38: {
                                        if s_i32_0 != 0 {
                                            vm.deduct_1(host)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                            s_i32_3 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                                        } else {
                                            vm.deduct_1(host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l45, l44, host)?;
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l42), host)?;
                                                    l46 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l8, 5i32, l40, l46, l45, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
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
            vm.deduct_1(host)?;
            l47 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l49 = s_i32_0;
            l50 = 0i32;
            'blk_40: {
                'blk_41: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l50, l49) != 0 {
                        break 'blk_40;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 4i32)), 0u32)?;
                    l51 = s_i32_0;
                    'blk_42: {
                        vm.enter_call()?;
                        let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l51, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l50 = ops::i32_add(l50, 1i32);
                    continue 'blk_41;
                    break 'blk_41;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2212i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 17i32, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l53 = s_i32_0;
            l54 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
            l55 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
            l56 = s_i32_0;
            l57 = 0i32;
            'blk_44: {
                'blk_45: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l57, l56) != 0 {
                        break 'blk_44;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l55, ops::i32_mul(l57, 4i32)), 0u32)?;
                    l58 = s_i32_0;
                    'blk_46: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 15i32, host)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l58, 40u32)?;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                l59 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 16u32)?;
                                s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                l60 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 16u32)?;
                                l61 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                                l62 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
                                l63 = s_i32_0;
                                l64 = 0i32;
                                'blk_48: {
                                    'blk_49: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l64, l63) != 0 {
                                            break 'blk_48;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l62, ops::i32_mul(l64, 4i32)), 0u32)?;
                                        l65 = s_i32_0;
                                        'blk_50: {
                                            s_i32_4 = ops::i32_load(vm, 0, l65, 0u32)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l60, s_i32_1, host)?;
                                        }
                                        l64 = ops::i32_add(l64, 1i32);
                                        continue 'blk_49;
                                        break 'blk_49;
                                    }
                                }
                                s_i32_1 = ops::i32_load(vm, 0, l59, 12u32)?;
                                l66 = s_i32_1;
                                s_i32_4 = ops::i32_load(vm, 0, l59, 8u32)?;
                                s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                l67 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l60, host)?;
                                l68 = s_i32_1;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                                l69 = s_i32_1;
                                ops::i32_store(vm, 0, l69, 0u32, l66)?;
                                ops::i32_store(vm, 0, l69, 4u32, l67)?;
                                ops::i32_store(vm, 0, l69, 8u32, l68)?;
                                l70 = l69;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l71 = s_i32_1;
                                ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                ops::i32_store(vm, 0, l71, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l71, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l71, 16u32, l70)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l53, l71, host)?;
                                l53 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l57 = ops::i32_add(l57, 1i32);
                    continue 'blk_45;
                    break 'blk_45;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            l72 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
            l74 = s_i32_0;
            l75 = 0i32;
            'blk_51: {
                'blk_52: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l75, l74) != 0 {
                        break 'blk_51;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l73, ops::i32_mul(l75, 4i32)), 0u32)?;
                    l76 = s_i32_0;
                    'blk_53: {
                        s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
                        l77 = s_i32_0;
                        l78 = l52;
                        l79 = l53;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                        l80 = s_i32_0;
                        ops::i32_store(vm, 0, l80, 0u32, l77)?;
                        ops::i32_store(vm, 0, l80, 4u32, l78)?;
                        ops::i32_store(vm, 0, l80, 8u32, l79)?;
                        l81 = l80;
                        vm.enter_call()?;
                        let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l81, l4, l5, l6, l7, l8, l9, l76, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l76, 0u32)?;
                        l82 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l82, 12i32, host)?;
                        'blk_54: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l82, 13i32, host)?;
                            }
                        }
                        'blk_55: {
                            if s_i32_0 != 0 {
                                s_i32_3 = ops::i32_load(vm, 0, l76, 24u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
                                l83 = s_i32_0;
                                s_i32_1 = ops::i32_load(vm, 0, l76, 12u32)?;
                                l84 = s_i32_1;
                                l85 = l83;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                l86 = s_i32_1;
                                ops::i32_store(vm, 0, l86, 0u32, l84)?;
                                ops::i32_store(vm, 0, l86, 4u32, l85)?;
                                l87 = l86;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l88 = s_i32_1;
                                ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                                ops::i32_store(vm, 0, l88, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l88, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l88, 16u32, l87)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l52, l88, host)?;
                                l52 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l75 = ops::i32_add(l75, 1i32);
                    continue 'blk_52;
                    break 'blk_52;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 18i32, host)?;
    'blk_56: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 19i32, host)?;
    'blk_57: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2449i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 20i32, host)?;
    'blk_58: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l89 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l90 = s_i32_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2450i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l89, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l90, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l91 = l90;
            l92 = l89;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, l91)?;
            ops::i32_store(vm, 0, l93, 4u32, l92)?;
            l94 = l93;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
            l95 = s_i32_1;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l95, 16u32, l94)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, s_i32_0, l95, host)?;
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l97 = s_i32_0;
            l98 = l96;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l99 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, l97)?;
            ops::i32_store(vm, 0, l100, 4u32, l98)?;
            ops::i32_store(vm, 0, l100, 8u32, l99)?;
            l101 = l100;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l101, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 21i32, host)?;
    'blk_59: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2451i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 22i32, host)?;
    'blk_60: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2452i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 23i32, host)?;
    'blk_61: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_62: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 24i32, host)?;
    'blk_63: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 25i32, host)?;
    'blk_64: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 29usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 26i32, host)?;
    'blk_65: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 27i32, host)?;
    'blk_66: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            s_i32_13 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 31usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, s_i32_13, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 28i32, host)?;
    'blk_67: {
        if s_i32_0 != 0 {
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_14 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_11 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 32usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 29i32, host)?;
    'blk_68: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l102 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_69: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
            l103 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l103), host)?;
            l104 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l104, 16u32)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 32u32)?;
            l106 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l105, 4u32)?;
            l107 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = ops::i32_load(vm, 0, l106, 4u32)?;
            'blk_70: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), l107) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l108 = 0i64;
            'blk_71: {
                'blk_72: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l108, l107)) != 0 {
                        break 'blk_71;
                    }
                    l109 = 0i64;
                    'blk_73: {
                        'blk_74: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l109, l108)) != 0 {
                                break 'blk_73;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l106, l109, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l106, l108, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, s_i32_1, host)?;
                            'blk_75: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l109, 1i64, host)?;
                            l109 = s_i64_0;
                            continue 'blk_74;
                            break 'blk_74;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l108, 1i64, host)?;
                    l108 = s_i64_0;
                    continue 'blk_72;
                    break 'blk_72;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, l107, host)?;
            l110 = s_i32_0;
            l111 = 1i32;
            l112 = 0i64;
            'blk_76: {
                'blk_77: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l112, l107)) != 0 {
                        break 'blk_76;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l105, l112, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l113 = s_i32_0;
                    l114 = 0i32;
                    l115 = 0i64;
                    l116 = 0i64;
                    'blk_78: {
                        'blk_79: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l116, l107)) != 0 {
                                break 'blk_78;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l106, l116, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, l113, host)?;
                            'blk_80: {
                                if s_i32_0 != 0 {
                                    l114 = 1i32;
                                    l115 = l116;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l116, 1i64, host)?;
                            l116 = s_i64_0;
                            continue 'blk_79;
                            break 'blk_79;
                        }
                    }
                    'blk_81: {
                        if ops::i32_eqz(l114) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    'blk_82: {
                        if ops::i64_ne(l115, l112) != 0 {
                            l111 = 0i32;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l110, l115, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l112, 1i64, host)?;
                    l112 = s_i64_0;
                    continue 'blk_77;
                    break 'blk_77;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l110, host)?;
            l117 = s_i32_0;
            'blk_83: {
                if l111 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l10, host)?;
                }
            }
            'blk_84: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l103, host)?;
                    l118 = 0i64;
                    'blk_85: {
                        'blk_86: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l118, l107)) != 0 {
                                break 'blk_85;
                            }
                            s_i64_11 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l117, l118, host)?;
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l106, s_i64_11, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l118, 1i64, host)?;
                            l118 = s_i64_0;
                            continue 'blk_86;
                            break 'blk_86;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    return Ok(());
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, l107, host)?;
                    l119 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    l120 = 0i64;
                    'blk_87: {
                        'blk_88: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l120, l107)) != 0 {
                                break 'blk_87;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l106, l120, host)?;
                            l121 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l121, 0u32)?;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l104, s_i32_1, host)?;
                            l122 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l105, l122, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l123 = s_i32_0;
                            s_i32_3 = ops::i32_load(vm, 0, l121, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                            l124 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l124, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            'blk_89: {
                                if s_i32_0 != 0 {
                                    s_i32_10 = ops::i32_load(vm, 0, l121, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                                    vm.exit_call();
                                    __call_res?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                                    return Ok(());
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
                            l125 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l119, l125, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l123, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l125, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, l121, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l120, 1i64, host)?;
                            l120 = s_i64_0;
                            continue 'blk_88;
                            break 'blk_88;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l119, host)?;
                    l126 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l103, host)?;
                    l127 = 0i64;
                    'blk_90: {
                        'blk_91: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l127, l107)) != 0 {
                                break 'blk_90;
                            }
                            s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l117, l127, host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l126, s_i64_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l127, 1i64, host)?;
                            l127 = s_i64_0;
                            continue 'blk_91;
                            break 'blk_91;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 30i32, host)?;
    'blk_92: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l128 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l128, host)?;
            l129 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l129, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_93: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l128, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l129, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_94: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l129, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l130 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l130, s_i32_1, host)?;
            l131 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l128, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l131, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 31i32, host)?;
    'blk_95: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l132 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l132, host)?;
            l133 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_96: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l132, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_97: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l133, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l134 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l134, s_i32_1, host)?;
            l135 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l132, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l135, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 32i32, host)?;
    'blk_98: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l136 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l136, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 24i32, host)?;
            'blk_99: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
            l137 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l137), host)?;
            l138 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 43usize, l138, s_i32_1, host)?;
            l139 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l138, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l139, host)?;
            l140 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
            'blk_100: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_101: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                    l141 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l141, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                    'blk_102: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            return Ok(());
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l140, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 44usize, l141, s_i32_1, host)?;
                    'blk_103: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_104: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 3i32, l137, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 207i32, l139, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l138, 20u32)?;
            l142 = s_i32_0;
            l143 = 0i64;
            'blk_105: {
                'blk_106: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l142, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l143, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_105;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l140, 4u32)?;
                    'blk_107: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 45usize, l143, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l140, 12u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_108: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l142, l143, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l143, 1i64, host)?;
                    l143 = s_i64_0;
                    continue 'blk_106;
                    break 'blk_106;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 33i32, host)?;
    'blk_109: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l144 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l144, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 34i32, host)?;
    'blk_110: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l145 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l145, host)?;
            l146 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_111: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l145, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l145, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 35i32, host)?;
    'blk_112: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l147 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l148 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l148, host)?;
            l149 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l149, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_113: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l148, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_114: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l148, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 24i32, host)?;
                    'blk_115: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l148, host);
                            vm.exit_call();
                            __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                        }
                    }
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l148, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 36i32, host)?;
    'blk_116: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l150 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l151 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l151, host)?;
            l152 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l152, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_117: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l151, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l150, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_118: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l151, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l150, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l151, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 37i32, host)?;
    'blk_119: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l153 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_120: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l153, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l154 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l154, 5u32)?;
            'blk_121: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l154, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_122: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l155 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l155, host)?;
            l156 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_123: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l155, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l153, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 2i32, s_i32_7, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l155, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 38i32, host)?;
    'blk_124: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l157 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l157, host)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_125: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_126: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l158, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l159 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l159, 5u32)?;
            'blk_127: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l159, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_128: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 39i32, host)?;
    'blk_129: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l160 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l160, host)?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            l162 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 47usize, l1, l161, host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 36u32)?;
            l164 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l165 = s_i32_0;
            l166 = 0i64;
            'blk_131: {
                'blk_132: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l164, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l166, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_131;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l164, l166, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 48usize, l163, s_i32_1, host)?;
                    l167 = s_i64_0;
                    l168 = 0i64;
                    'blk_133: {
                        'blk_134: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l168, l166)) != 0 {
                                break 'blk_133;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 49usize, l165, l168, host)?;
                            'blk_135: {
                                if ops::i64_eq(s_i64_0, l167) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l168, 1i64, host)?;
                            l168 = s_i64_0;
                            continue 'blk_134;
                            break 'blk_134;
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l165, l167, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l166, 1i64, host)?;
                    l166 = s_i64_0;
                    continue 'blk_132;
                    break 'blk_132;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l165, host)?;
            l169 = s_i32_0;
            'blk_136: {
                if ops::i32_eq(l12, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l163, 4u32)?;
                    'blk_137: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l163, 4u32)?;
                    'blk_138: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l170 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l161, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l170, host)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
            'blk_139: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_140: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2454i32, host)?;
                        }
                    }
                } else {
                    'blk_141: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            l171 = 0i64;
                            'blk_142: {
                                'blk_143: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l164, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l171, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_142;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l169, l171, host)?;
                                    l172 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l162, l170, l172, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l163, l172, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l164, l171, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l170, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l171, 1i64, host)?;
                                    l171 = s_i64_0;
                                    continue 'blk_143;
                                    break 'blk_143;
                                }
                            }
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 52usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
                            l173 = s_i64_0;
                            l174 = 0i64;
                            'blk_144: {
                                'blk_145: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l174, l173)) != 0 {
                                        break 'blk_144;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l169, l174, host)?;
                                    l175 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l162, l170, l175, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l163, l175, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l164, l174, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l170, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l174, 1i64, host)?;
                                    l174 = s_i64_0;
                                    continue 'blk_145;
                                    break 'blk_145;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l169, l173, host)?;
                            l176 = s_i64_0;
                            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l163, l176, host)?;
                            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l164, l173, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l170, s_i32_11, s_i32_12, host)?;
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 40i32, host)?;
    'blk_146: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l177 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l177, host)?;
            l178 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l178, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_147: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l177, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l179 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l180 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l178, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
            'blk_148: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l178, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l180, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l177, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
                    'blk_149: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            s_i32_8 = ops::i32_load(vm, 0, l179, 8u32)?;
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_8, 0i64, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
                            'blk_150: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                    l181 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l181, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                                    'blk_151: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        } else {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l181, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l178, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
            'blk_152: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l179, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 20i32, host)?;
                    'blk_153: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l178, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l182 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l179, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l183 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_154: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 1i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l184 = s_i64_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    vm.deduct_1(host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l178, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l180, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_fb11afb39efe(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l177, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l183, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_155: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l184, host)?;
                        } else {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l183, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l184, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l182, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 0i32, host)?;
                    'blk_156: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l180, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_386fc76c927a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_3 = ops::i32_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2203i32, host)?;
    s_i32_1 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l0, s_i32_1, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, l11, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l14 = s_i32_0;
    l15 = l13;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_4: {
                s_i32_3 = ops::i32_load(vm, 0, l19, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, 1i32, s_i32_3, host)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 17i32, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2205i32, host)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l0, l1, l2, l4, l5, l6, l7, l8, l20, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                l21 = s_i32_1;
                l22 = l20;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
                l23 = s_i32_1;
                ops::i32_store(vm, 0, l23, 0u32, l21)?;
                ops::i32_store(vm, 0, l23, 4u32, l22)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l14, l23, host)?;
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 0i32, host)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l25)?;
            ops::i32_store(vm, 0, l30, 4u32, l27)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2206i32, host)?;
            l32 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l34 = s_i32_0;
            l35 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l35, l34) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                    l36 = s_i32_0;
                    'blk_9: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2208i32, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                        l37 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                        l38 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                        l39 = s_i32_0;
                        l40 = 0i32;
                        'blk_10: {
                            'blk_11: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l40, l39) != 0 {
                                    break 'blk_10;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
                                l41 = s_i32_0;
                                'blk_12: {
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l31, l4, l5, l6, l7, l8, l9, l41, host)?;
                                }
                                l40 = ops::i32_add(l40, 1i32);
                                continue 'blk_11;
                                break 'blk_11;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2209i32, host)?;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l36, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 0i32, host)?;
                        'blk_13: {
                            if s_i32_0 != 0 {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
                            } else {
                                s_i32_10 = ops::i32_load(vm, 0, l36, 8u32)?;
                                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l31, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2210i32, host)?;
                    }
                    l35 = ops::i32_add(l35, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2207i32, host)?;
        } else {
        }
    }
    l42 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l14, host)?;
    l43 = s_i32_0;
    l44 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, l42)?;
    ops::i32_store(vm, 0, l45, 4u32, l43)?;
    ops::i32_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    s_i32_10 = ops::i32_load(vm, 0, l10, 24u32)?;
    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l0, l1, l2, l46, l4, l5, l6, l7, l8, l9, s_i32_10, host)?;
    let __t0 = l0;
    let __t1 = 2204i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_386fc76c927a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_386fc76c927a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, p8, p9, p10, p11, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4f6b6ae79126_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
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
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 32u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 36u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 256i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, 0i64, 1i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
    l12 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                'blk_4: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l16, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l16, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l16, 16u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                        l18 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                        l19 = s_i32_0;
                        l20 = 0i32;
                        'blk_5: {
                            'blk_6: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l20, l19) != 0 {
                                    break 'blk_5;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                                l21 = s_i32_0;
                                'blk_7: {
                                    s_i32_8 = ops::i32_load(vm, 0, l21, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                                }
                                l20 = ops::i32_add(l20, 1i32);
                                continue 'blk_6;
                                break 'blk_6;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_8;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_10: {
                s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
                'blk_11: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l26, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        s_i32_8 = ops::i32_load(vm, 0, l26, 16u32)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
    l29 = s_i32_0;
    l30 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l30, l29) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
            l31 = s_i32_0;
            'blk_14: {
                s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                'blk_15: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2217i32, host)?;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l31, 4u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 8u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                        s_i32_1 = ops::i32_load(vm, 0, l31, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l7, 207i32, host)?;
                        s_i32_0 = ops::i32_load(vm, 0, l31, 20u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                        l33 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                        l34 = s_i32_0;
                        l35 = 0i32;
                        'blk_16: {
                            'blk_17: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l35, l34) != 0 {
                                    break 'blk_16;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                                l36 = s_i32_0;
                                'blk_18: {
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, l36, host)?;
                                }
                                l35 = ops::i32_add(l35, 1i32);
                                continue 'blk_17;
                                break 'blk_17;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, 2218i32, host)?;
                    } else {
                    }
                }
            }
            l30 = ops::i32_add(l30, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 0i32, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l37)?;
    ops::i32_store(vm, 0, l42, 4u32, l39)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    s_i32_0 = ops::i32_load(vm, 0, l3, 56u32)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
    l46 = s_i32_0;
    l47 = 0i32;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l47, l46) != 0 {
                break 'blk_19;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l45, ops::i32_mul(l47, 4i32)), 0u32)?;
            l48 = s_i32_0;
            'blk_21: {
                s_i32_1 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                s_i32_0 = l7;
                'blk_22: {
                    if s_i32_1 != 0 {
                        s_i32_1 = 2200i32;
                    } else {
                        s_i32_1 = 2199i32;
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 4u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_11 = ops::i32_load(vm, 0, l48, 8u32)?;
                s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l1, l2, 1i32, s_i32_11, host)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 7usize, l7, l1, l2, l5, l6, l8, l9, l10, s_i32_8, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l48, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l7, s_i32_1, host)?;
                s_i32_10 = ops::i32_load(vm, 0, l48, 16u32)?;
                dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 12usize, l7, l1, l2, l43, l5, l6, l8, l9, l10, l11, s_i32_10, host)?;
            }
            l47 = ops::i32_add(l47, 1i32);
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
    l50 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
    l52 = s_i32_0;
    l53 = 0i32;
    'blk_23: {
        'blk_24: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l53, l52) != 0 {
                break 'blk_23;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l51, ops::i32_mul(l53, 4i32)), 0u32)?;
            l54 = s_i32_0;
            'blk_25: {
                s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                'blk_26: {
                    if ops::i32_eq(s_i32_0, l4) != 0 {
                        s_i32_1 = ops::i32_load(vm, 0, l54, 16u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l49, s_i32_1, host)?;
                    } else {
                    }
                }
            }
            l53 = ops::i32_add(l53, 1i32);
            continue 'blk_24;
            break 'blk_24;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l49, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 60u32)?;
    l56 = s_i32_0;
    l57 = 0i64;
    'blk_27: {
        'blk_28: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l56, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l57, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_27;
            }
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l58 = s_i32_3;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l56, l57, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l55, l57, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l7, l1, l2, l58, l5, l6, l8, l9, l10, l11, s_i32_10, s_i32_11, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l57, 1i64, host)?;
            l57 = s_i64_0;
            continue 'blk_28;
            break 'blk_28;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2192i32, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 24u32)?;
    'blk_29: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2194i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 28u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
        } else {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
        }
    }
    l59 = 0i64;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_30;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l6, l59, host)?;
            l60 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
            l61 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2195i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l60, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
            l62 = 1i32;
            'blk_32: {
                'blk_33: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_34: {
                        if ops::i64_lt_u(l59, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = l62;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_32;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l6, l59, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, s_i32_0, l61, host)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2197i32, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l63, 8u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 20usize, l0, s_i32_1, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            'blk_36: {
                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 316i32, host)?;
                                } else {
                                    s_i32_1 = ops::i32_load(vm, 0, l63, 12u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l59, 1i64, host)?;
                            l59 = s_i64_0;
                        } else {
                            l62 = 0i32;
                        }
                    }
                    continue 'blk_33;
                    break 'blk_33;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2196i32, host)?;
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l10, host)?;
    l64 = s_i32_0;
    l65 = l64;
    s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
    l66 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
    l67 = s_i32_0;
    l68 = 0i32;
    'blk_37: {
        'blk_38: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l68, l67) != 0 {
                break 'blk_37;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l66, ops::i32_mul(l68, 4i32)), 0u32)?;
            l69 = s_i32_0;
            'blk_39: {
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2195i32, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l69, 12u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 18usize, l0, s_i32_1, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2197i32, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l69, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l69, 8u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, s_i32_1, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, 2196i32, host)?;
            }
            l68 = ops::i32_add(l68, 1i32);
            continue 'blk_38;
            break 'blk_38;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l0, s_i32_1, host)?;
    let __t0 = l0;
    let __t1 = 2193i32;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_4f6b6ae79126(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_4f6b6ae79126_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7c83684e8043(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l1, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l2 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l1, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l3 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l3, 2192i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
                    l4 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l4, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, s_i32_1, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                    l1 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l3, 2221i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l1, host)?;
                            l5 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l5, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, s_i32_1, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l5, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l1 = s_i64_0;
                        } else {
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_53d4c1e4f00f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i64_3: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 0i32;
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
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l2 = 1i32;
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_5: {
        if ops::i32_eqz(l2) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l11 = s_i32_0;
    l12 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1, l12, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l10, l12, host)?;
                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 5usize, l11, l9, s_i32_2, l13, host)?;
                } else {
                    s_i64_2 = ops::i64_load(vm, 0, l13, 8u32)?;
                    s_i64_3 = ops::i64_load(vm, 0, l13, 16u32)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, s_i64_2, s_i64_3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l11, s_i32_1, host)?;
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l12, 1i64, host)?;
            l12 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l11, host)?;
    l14 = s_i32_0;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_abd076428b0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 19i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, 0i64, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l4, 16u32, 110i32)?;
            ops::i32_store8(vm, 0, l4, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l4, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l4, 19u32, 101i32)?;
            l5 = l4;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l7)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l11, 18u32, 109i32)?;
            ops::i32_store8(vm, 0, l11, 19u32, 101i32)?;
            l12 = l11;
            l13 = 1i32;
            l14 = l3;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store8(vm, 0, l16, 4u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l14)?;
            ops::i32_store(vm, 0, l16, 12u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l18, 16u32, l10)?;
            ops::i32_store(vm, 0, l18, 20u32, l17)?;
            l19 = l18;
            return Ok(l19);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 20i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, 0i64, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l22, 16u32, 111i32)?;
            ops::i32_store8(vm, 0, l22, 17u32, 107i32)?;
            l23 = l22;
            l24 = ops::i32_eqz(l21);
            l25 = l20;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l23)?;
            ops::i32_store8(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l25)?;
            ops::i32_store(vm, 0, l27, 12u32, l26)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l29, 16u32, 101i32)?;
            ops::i32_store8(vm, 0, l29, 17u32, 114i32)?;
            ops::i32_store8(vm, 0, l29, 18u32, 114i32)?;
            l30 = l29;
            l31 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 15i32, host)?;
            l32 = s_i32_0;
            'blk_3: {
                if l21 != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l30)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l34, 4u32, l31)?;
            ops::i32_store(vm, 0, l34, 8u32, l32)?;
            ops::i32_store(vm, 0, l34, 12u32, l33)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l36, 16u32, l28)?;
            ops::i32_store(vm, 0, l36, 20u32, l35)?;
            l37 = l36;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 15i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l38, 16u32, 8606216600190023279i64)?;
            l39 = l38;
            l40 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l41 = s_i32_0;
            l42 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l39)?;
            ops::i32_store8(vm, 0, l43, 4u32, l40)?;
            ops::i32_store(vm, 0, l43, 8u32, l41)?;
            ops::i32_store(vm, 0, l43, 12u32, l42)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7957695010998479204i64)?;
            ops::i32_store8(vm, 0, l45, 24u32, 66i32)?;
            ops::i32_store8(vm, 0, l45, 25u32, 121i32)?;
            ops::i32_store8(vm, 0, l45, 26u32, 90i32)?;
            ops::i32_store8(vm, 0, l45, 27u32, 101i32)?;
            ops::i32_store8(vm, 0, l45, 28u32, 114i32)?;
            ops::i32_store8(vm, 0, l45, 29u32, 111i32)?;
            l46 = l45;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l48 = s_i32_0;
            l49 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l46)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l50, 4u32, l47)?;
            ops::i32_store(vm, 0, l50, 8u32, l48)?;
            ops::i32_store(vm, 0, l50, 12u32, l49)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l52, 16u32, 8462055232039581039i64)?;
            ops::i32_store8(vm, 0, l52, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l52, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l52, 26u32, 115i32)?;
            l53 = l52;
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l55 = s_i32_0;
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l53)?;
            ops::i32_store8(vm, 0, l57, 4u32, l54)?;
            ops::i32_store(vm, 0, l57, 8u32, l55)?;
            ops::i32_store(vm, 0, l57, 12u32, l56)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l59, 16u32, 8449437233025348198i64)?;
            ops::i32_store8(vm, 0, l59, 24u32, 102i32)?;
            ops::i32_store8(vm, 0, l59, 25u32, 102i32)?;
            ops::i32_store8(vm, 0, l59, 26u32, 101i32)?;
            ops::i32_store8(vm, 0, l59, 27u32, 114i32)?;
            l60 = l59;
            l61 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l62 = s_i32_0;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, l60)?;
            ops::i32_store8(vm, 0, l64, 4u32, l61)?;
            ops::i32_store(vm, 0, l64, 8u32, l62)?;
            ops::i32_store(vm, 0, l64, 12u32, l63)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
            l66 = s_i32_0;
            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
            ops::i32_store(vm, 0, l66, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l66, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l66, 16u32, 5000237400500629097i64)?;
            ops::i32_store8(vm, 0, l66, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l66, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l66, 26u32, 111i32)?;
            ops::i32_store8(vm, 0, l66, 27u32, 100i32)?;
            ops::i32_store8(vm, 0, l66, 28u32, 105i32)?;
            ops::i32_store8(vm, 0, l66, 29u32, 110i32)?;
            ops::i32_store8(vm, 0, l66, 30u32, 103i32)?;
            l67 = l66;
            l68 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l69 = s_i32_0;
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l67)?;
            ops::i32_store8(vm, 0, l71, 4u32, l68)?;
            ops::i32_store(vm, 0, l71, 8u32, l69)?;
            ops::i32_store(vm, 0, l71, 12u32, l70)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l73, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l73, 24u32, 5936663936071463796i64)?;
            ops::i32_store8(vm, 0, l73, 32u32, 97i32)?;
            ops::i32_store8(vm, 0, l73, 33u32, 110i32)?;
            ops::i32_store8(vm, 0, l73, 34u32, 103i32)?;
            ops::i32_store8(vm, 0, l73, 35u32, 101i32)?;
            l74 = l73;
            l75 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l76 = s_i32_0;
            l77 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l74)?;
            ops::i32_store8(vm, 0, l78, 4u32, l75)?;
            ops::i32_store(vm, 0, l78, 8u32, l76)?;
            ops::i32_store(vm, 0, l78, 12u32, l77)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l80 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 12i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 12i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l80, 16u32, 7593427848265884016i64)?;
            ops::i32_store8(vm, 0, l80, 24u32, 108i32)?;
            ops::i32_store8(vm, 0, l80, 25u32, 117i32)?;
            ops::i32_store8(vm, 0, l80, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l80, 27u32, 101i32)?;
            l81 = l80;
            l82 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l83 = s_i32_0;
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, l81)?;
            ops::i32_store8(vm, 0, l85, 4u32, l82)?;
            ops::i32_store(vm, 0, l85, 8u32, l83)?;
            ops::i32_store(vm, 0, l85, 12u32, l84)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l87, 16u32, 8386658464824651381i64)?;
            ops::i32_store8(vm, 0, l87, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l87, 25u32, 100i32)?;
            ops::i32_store8(vm, 0, l87, 26u32, 78i32)?;
            ops::i32_store8(vm, 0, l87, 27u32, 111i32)?;
            ops::i32_store8(vm, 0, l87, 28u32, 110i32)?;
            ops::i32_store8(vm, 0, l87, 29u32, 101i32)?;
            l88 = l87;
            l89 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l90 = s_i32_0;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, l88)?;
            ops::i32_store8(vm, 0, l92, 4u32, l89)?;
            ops::i32_store(vm, 0, l92, 8u32, l90)?;
            ops::i32_store(vm, 0, l92, 12u32, l91)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l94, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l94, 24u32, 8027758030729343860i64)?;
            ops::i64_store(vm, 0, l94, 32u32, 7453001439825392754i64)?;
            ops::i32_store8(vm, 0, l94, 40u32, 101i32)?;
            l95 = l94;
            l96 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l97 = s_i32_0;
            l98 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, l95)?;
            ops::i32_store8(vm, 0, l99, 4u32, l96)?;
            ops::i32_store(vm, 0, l99, 8u32, l97)?;
            ops::i32_store(vm, 0, l99, 12u32, l98)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 40i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
            ops::i32_store(vm, 0, l101, 4u32, 24i32)?;
            ops::i32_store(vm, 0, l101, 8u32, 24i32)?;
            ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l101, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l101, 24u32, 8245886844028941172i64)?;
            ops::i64_store(vm, 0, l101, 32u32, 7306930284706161005i64)?;
            l102 = l101;
            l103 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l104 = s_i32_0;
            l105 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l102)?;
            ops::i32_store8(vm, 0, l106, 4u32, l103)?;
            ops::i32_store(vm, 0, l106, 8u32, l104)?;
            ops::i32_store(vm, 0, l106, 12u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 41i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l108, 16u32, 8453100805366314350i64)?;
            ops::i64_store(vm, 0, l108, 24u32, 7597103515385295732i64)?;
            ops::i64_store(vm, 0, l108, 32u32, 7453001439861043043i64)?;
            ops::i32_store8(vm, 0, l108, 40u32, 101i32)?;
            l109 = l108;
            vm.deduct_1(host)?;
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 0i32, host)?;
            l111 = s_i32_0;
            l112 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l109)?;
            ops::i32_store8(vm, 0, l113, 4u32, l110)?;
            ops::i32_store(vm, 0, l113, 8u32, l111)?;
            ops::i32_store(vm, 0, l113, 12u32, l112)?;
            l114 = l113;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 60i32, host)?;
            l115 = s_i32_0;
            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
            ops::i32_store(vm, 0, l115, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l115, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l115, 16u32, l44)?;
            ops::i32_store(vm, 0, l115, 20u32, l51)?;
            ops::i32_store(vm, 0, l115, 24u32, l58)?;
            ops::i32_store(vm, 0, l115, 28u32, l65)?;
            ops::i32_store(vm, 0, l115, 32u32, l72)?;
            ops::i32_store(vm, 0, l115, 36u32, l79)?;
            ops::i32_store(vm, 0, l115, 40u32, l86)?;
            ops::i32_store(vm, 0, l115, 44u32, l93)?;
            ops::i32_store(vm, 0, l115, 48u32, l100)?;
            ops::i32_store(vm, 0, l115, 52u32, l107)?;
            ops::i32_store(vm, 0, l115, 56u32, l114)?;
            l116 = l115;
            return Ok(l116);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 24i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l117 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l117, 16u32)?;
            l118 = s_i32_0;
            return Ok(l118);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_6ab7da588dbe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l1, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l3 = l2;
                    return Ok(l3);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_dcf85edc6eef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 19i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            'blk_2: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2532i32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 20i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            'blk_4: {
                if ops::i64_eq(l3, 1i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2532i32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 15i32, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, 203i32, l3, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, 24i32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2535i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 2547i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l0, l2, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 4usize, l0, 0i64, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 5usize, l0, 207i32, l3, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_2b44aaeb597d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 1i64;
    l4 = 0i64;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l6 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 2i64, host)?;
                    l2 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l7, 270i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
                            l8 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                            l2 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l7, 260i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
                                    l9 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l9, 16u32)?;
                                    l2 = s_i64_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l7, 203i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                            l10 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                            'blk_9: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                                            l2 = s_i64_0;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l7, 6i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l2, host)?;
                                                    l11 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                                    'blk_11: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l11, 16u32)?;
                                                    l2 = s_i64_0;
                                                } else {
                                                    'blk_12: {
                                                        if ops::i32_eq(l7, 2206i32) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                            l4 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                            l2 = s_i64_0;
                                                        } else {
                                                            'blk_13: {
                                                                if ops::i32_eq(l7, 2207i32) != 0 {
                                                                    'blk_14: {
                                                                        if ops::i64_eq(l4, 0i64) != 0 {
                                                                            return Err(WasmTrap::Unreachable);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l4, 1i64, host)?;
                                                                    l4 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                    l2 = s_i64_0;
                                                                } else {
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l7, 2203i32) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                            l3 = s_i64_0;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                            l2 = s_i64_0;
                                                                        } else {
                                                                            'blk_16: {
                                                                                if ops::i32_eq(l7, 2204i32) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l3, 1i64, host)?;
                                                                                    l3 = s_i64_0;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                                    l2 = s_i64_0;
                                                                                } else {
                                                                                    'blk_17: {
                                                                                        if ops::i64_eq(l4, 0i64) != 0 {
                                                                                            'blk_18: {
                                                                                                if ops::i32_eq(l7, 2454i32) != 0 {
                                                                                                    l5 = 1i32;
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                                                    l2 = s_i64_0;
                                                                                                } else {
                                                                                                    'blk_19: {
                                                                                                        if ops::i32_eq(l7, 2211i32) != 0 {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                                                                                            l12 = s_i32_0;
                                                                                                            s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
                                                                                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l13 = s_i32_4;
                                                                                                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                                                                                                            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l14 = s_i32_5;
                                                                                                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                                                                                                            s_i32_6 = ops::i32_load(vm, 0, l12, 0u32)?;
                                                                                                            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l15 = s_i32_7;
                                                                                                            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                                                                                                            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l16 = s_i32_8;
                                                                                                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                                                                                            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l17 = s_i32_9;
                                                                                                            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                                                                                            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l18 = s_i32_10;
                                                                                                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                                                                                            s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                            l19 = s_i32_11;
                                                                                                            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                                                                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 16i32, 0i32, s_i32_3, l13, l14, s_i32_6, l15, l16, l17, l18, l19, host)?;
                                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l6, s_i32_1, host)?;
                                                                                                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                                                                                                            l2 = s_i64_0;
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                                                            l2 = s_i64_0;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                                                                                            l2 = s_i64_0;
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
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_20: {
        if l5 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l20 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l21 = s_i32_3;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l22 = s_i32_4;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l23 = s_i32_6;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l6, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l24 = s_i32_8;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l25 = s_i32_9;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l26 = s_i32_10;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 0i32, l20, s_i32_2, l21, l22, s_i32_5, l23, s_i32_7, l24, l25, l26, host)?;
    l27 = s_i32_0;
    l28 = l27;
    l29 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    l31 = l30;
    return Ok(l31);
    }

}
