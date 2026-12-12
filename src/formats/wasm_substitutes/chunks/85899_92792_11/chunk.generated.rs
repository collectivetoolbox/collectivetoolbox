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

//! Generated native Rust WebAssembly substitute chunk `85899_92792_11`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_b6e53cf02c37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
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
    let mut l116: i64 = 0i64;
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
    let mut l180: i64 = 0i64;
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
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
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
    let mut l282: i64 = 0i64;
    let mut l283: i64 = 0i64;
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
    let mut l296: i64 = 0i64;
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
    let mut l317: i64 = 0i64;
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
    let mut l330: i64 = 0i64;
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
    let mut l341: i64 = 0i64;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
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
    let mut l360: i64 = 0i64;
    let mut l361: i32 = 0i32;
    let mut l362: i64 = 0i64;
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
    let mut l373: i64 = 0i64;
    let mut l374: i64 = 0i64;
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
    let mut l399: i64 = 0i64;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i64 = 0i64;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i64 = 0i64;
    let mut l420: i64 = 0i64;
    let mut l421: i32 = 0i32;
    let mut l422: i64 = 0i64;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i64 = 0i64;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
    let mut l429: i64 = 0i64;
    let mut l430: i32 = 0i32;
    let mut l431: i64 = 0i64;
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
    let mut l445: i64 = 0i64;
    let mut l446: i32 = 0i32;
    let mut l447: i64 = 0i64;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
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
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i64 = 0i64;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i64 = 0i64;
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
    let mut l506: i64 = 0i64;
    let mut l507: i32 = 0i32;
    let mut l508: i64 = 0i64;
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
    let mut l520: i64 = 0i64;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i32 = 0i32;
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
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i32 = 0i32;
    let mut l548: i64 = 0i64;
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
    let mut l562: i64 = 0i64;
    let mut l563: i32 = 0i32;
    let mut l564: i64 = 0i64;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i32 = 0i32;
    let mut l575: i64 = 0i64;
    let mut l576: i64 = 0i64;
    let mut l577: i32 = 0i32;
    let mut l578: i32 = 0i32;
    let mut l579: i32 = 0i32;
    let mut l580: i32 = 0i32;
    let mut l581: i32 = 0i32;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
    let mut l585: i32 = 0i32;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i32 = 0i32;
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
    let mut l610: i32 = 0i32;
    let mut l611: i64 = 0i64;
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
    let mut l622: i64 = 0i64;
    let mut l623: i32 = 0i32;
    let mut l624: i64 = 0i64;
    let mut l625: i32 = 0i32;
    let mut l626: i32 = 0i32;
    let mut l627: i64 = 0i64;
    let mut l628: i32 = 0i32;
    let mut l629: i32 = 0i32;
    let mut l630: i64 = 0i64;
    let mut l631: i64 = 0i64;
    let mut l632: i64 = 0i64;
    let mut l633: i32 = 0i32;
    let mut l634: i64 = 0i64;
    let mut l635: i32 = 0i32;
    let mut l636: i32 = 0i32;
    let mut l637: i64 = 0i64;
    let mut l638: i32 = 0i32;
    let mut l639: i32 = 0i32;
    let mut l640: i64 = 0i64;
    let mut l641: i64 = 0i64;
    let mut l642: i64 = 0i64;
    let mut l643: i64 = 0i64;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i32 = 0i32;
    let mut l647: i32 = 0i32;
    let mut l648: i32 = 0i32;
    let mut l649: i32 = 0i32;
    let mut l650: i32 = 0i32;
    let mut l651: i32 = 0i32;
    let mut l652: i64 = 0i64;
    let mut l653: i64 = 0i64;
    let mut l654: i32 = 0i32;
    let mut l655: i32 = 0i32;
    let mut l656: i32 = 0i32;
    let mut l657: i32 = 0i32;
    let mut l658: i32 = 0i32;
    let mut l659: i32 = 0i32;
    let mut l660: i32 = 0i32;
    let mut l661: i32 = 0i32;
    let mut l662: i32 = 0i32;
    let mut l663: i64 = 0i64;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i32 = 0i32;
    let mut l669: i32 = 0i32;
    let mut l670: i32 = 0i32;
    let mut l671: i32 = 0i32;
    let mut l672: i32 = 0i32;
    let mut l673: i32 = 0i32;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i64 = 0i64;
    let mut l678: i32 = 0i32;
    let mut l679: i64 = 0i64;
    let mut l680: i32 = 0i32;
    let mut l681: i32 = 0i32;
    let mut l682: i32 = 0i32;
    let mut l683: i32 = 0i32;
    let mut l684: i32 = 0i32;
    let mut l685: i32 = 0i32;
    let mut l686: i32 = 0i32;
    let mut l687: i32 = 0i32;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i64 = 0i64;
    let mut l691: i64 = 0i64;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i32 = 0i32;
    let mut l695: i32 = 0i32;
    let mut l696: i32 = 0i32;
    let mut l697: i32 = 0i32;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i32 = 0i32;
    let mut l701: i32 = 0i32;
    let mut l702: i32 = 0i32;
    let mut l703: i32 = 0i32;
    let mut l704: i32 = 0i32;
    let mut l705: i32 = 0i32;
    let mut l706: i32 = 0i32;
    let mut l707: i32 = 0i32;
    let mut l708: i32 = 0i32;
    let mut l709: i32 = 0i32;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i64 = 0i64;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i32 = 0i32;
    let mut l721: i32 = 0i32;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i64 = 0i64;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i32 = 0i32;
    let mut l735: i32 = 0i32;
    let mut l736: i32 = 0i32;
    let mut l737: i32 = 0i32;
    let mut l738: i64 = 0i64;
    let mut l739: i32 = 0i32;
    let mut l740: i64 = 0i64;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i32 = 0i32;
    let mut l745: i32 = 0i32;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i32 = 0i32;
    let mut l749: i32 = 0i32;
    let mut l750: i32 = 0i32;
    let mut l751: i64 = 0i64;
    let mut l752: i64 = 0i64;
    let mut l753: i32 = 0i32;
    let mut l754: i32 = 0i32;
    let mut l755: i32 = 0i32;
    let mut l756: i32 = 0i32;
    let mut l757: i32 = 0i32;
    let mut l758: i32 = 0i32;
    let mut l759: i32 = 0i32;
    let mut l760: i32 = 0i32;
    let mut l761: i32 = 0i32;
    let mut l762: i32 = 0i32;
    let mut l763: i32 = 0i32;
    let mut l764: i32 = 0i32;
    let mut l765: i32 = 0i32;
    let mut l766: i32 = 0i32;
    let mut l767: i32 = 0i32;
    let mut l768: i32 = 0i32;
    let mut l769: i32 = 0i32;
    let mut l770: i32 = 0i32;
    let mut l771: i32 = 0i32;
    let mut l772: i32 = 0i32;
    let mut l773: i32 = 0i32;
    let mut l774: i32 = 0i32;
    let mut l775: i32 = 0i32;
    let mut l776: i32 = 0i32;
    let mut l777: i64 = 0i64;
    let mut l778: i32 = 0i32;
    let mut l779: i32 = 0i32;
    let mut l780: i32 = 0i32;
    let mut l781: i32 = 0i32;
    let mut l782: i32 = 0i32;
    let mut l783: i32 = 0i32;
    let mut l784: i32 = 0i32;
    let mut l785: i32 = 0i32;
    let mut l786: i32 = 0i32;
    let mut l787: i64 = 0i64;
    let mut l788: i32 = 0i32;
    let mut l789: i64 = 0i64;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i64 = 0i64;
    let mut l793: i32 = 0i32;
    let mut l794: i32 = 0i32;
    let mut l795: i64 = 0i64;
    let mut l796: i64 = 0i64;
    let mut l797: i64 = 0i64;
    let mut l798: i32 = 0i32;
    let mut l799: i64 = 0i64;
    let mut l800: i32 = 0i32;
    let mut l801: i32 = 0i32;
    let mut l802: i64 = 0i64;
    let mut l803: i32 = 0i32;
    let mut l804: i32 = 0i32;
    let mut l805: i64 = 0i64;
    let mut l806: i64 = 0i64;
    let mut l807: i32 = 0i32;
    let mut l808: i64 = 0i64;
    let mut l809: i32 = 0i32;
    let mut l810: i32 = 0i32;
    let mut l811: i32 = 0i32;
    let mut l812: i32 = 0i32;
    let mut l813: i32 = 0i32;
    let mut l814: i32 = 0i32;
    let mut l815: i32 = 0i32;
    let mut l816: i32 = 0i32;
    let mut l817: i32 = 0i32;
    let mut l818: i32 = 0i32;
    let mut l819: i64 = 0i64;
    let mut l820: i64 = 0i64;
    let mut l821: i32 = 0i32;
    let mut l822: i32 = 0i32;
    let mut l823: i32 = 0i32;
    let mut l824: i32 = 0i32;
    let mut l825: i32 = 0i32;
    let mut l826: i32 = 0i32;
    let mut l827: i32 = 0i32;
    let mut l828: i32 = 0i32;
    let mut l829: i32 = 0i32;
    let mut l830: i32 = 0i32;
    let mut l831: i32 = 0i32;
    let mut l832: i32 = 0i32;
    let mut l833: i32 = 0i32;
    let mut l834: i32 = 0i32;
    let mut l835: i32 = 0i32;
    let mut l836: i32 = 0i32;
    let mut l837: i32 = 0i32;
    let mut l838: i32 = 0i32;
    let mut l839: i32 = 0i32;
    let mut l840: i32 = 0i32;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i32 = 0i32;
    let mut l844: i32 = 0i32;
    let mut l845: i64 = 0i64;
    let mut l846: i64 = 0i64;
    let mut l847: i32 = 0i32;
    let mut l848: i32 = 0i32;
    let mut l849: i32 = 0i32;
    let mut l850: i32 = 0i32;
    let mut l851: i32 = 0i32;
    let mut l852: i32 = 0i32;
    let mut l853: i32 = 0i32;
    let mut l854: i32 = 0i32;
    let mut l855: i64 = 0i64;
    let mut l856: i32 = 0i32;
    let mut l857: i32 = 0i32;
    let mut l858: i32 = 0i32;
    let mut l859: i32 = 0i32;
    let mut l860: i32 = 0i32;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i32 = 0i32;
    let mut l864: i32 = 0i32;
    let mut l865: i32 = 0i32;
    let mut l866: i64 = 0i64;
    let mut l867: i64 = 0i64;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i32 = 0i32;
    let mut l874: i32 = 0i32;
    let mut l875: i32 = 0i32;
    let mut l876: i32 = 0i32;
    let mut l877: i32 = 0i32;
    let mut l878: i64 = 0i64;
    let mut l879: i32 = 0i32;
    let mut l880: i32 = 0i32;
    let mut l881: i32 = 0i32;
    let mut l882: i32 = 0i32;
    let mut l883: i32 = 0i32;
    let mut l884: i32 = 0i32;
    let mut l885: i32 = 0i32;
    let mut l886: i32 = 0i32;
    let mut l887: i32 = 0i32;
    let mut l888: i32 = 0i32;
    let mut l889: i64 = 0i64;
    let mut l890: i64 = 0i64;
    let mut l891: i32 = 0i32;
    let mut l892: i32 = 0i32;
    let mut l893: i32 = 0i32;
    let mut l894: i32 = 0i32;
    let mut l895: i32 = 0i32;
    let mut l896: i32 = 0i32;
    let mut l897: i32 = 0i32;
    let mut l898: i32 = 0i32;
    let mut l899: i32 = 0i32;
    let mut l900: i32 = 0i32;
    let mut l901: i32 = 0i32;
    let mut l902: i32 = 0i32;
    let mut l903: i32 = 0i32;
    let mut l904: i32 = 0i32;
    let mut l905: i32 = 0i32;
    let mut l906: i32 = 0i32;
    let mut l907: i32 = 0i32;
    let mut l908: i32 = 0i32;
    let mut l909: i32 = 0i32;
    let mut l910: i32 = 0i32;
    let mut l911: i32 = 0i32;
    let mut l912: i32 = 0i32;
    let mut l913: i32 = 0i32;
    let mut l914: i32 = 0i32;
    let mut l915: i32 = 0i32;
    let mut l916: i64 = 0i64;
    let mut l917: i64 = 0i64;
    let mut l918: i32 = 0i32;
    let mut l919: i64 = 0i64;
    let mut l920: i32 = 0i32;
    let mut l921: i32 = 0i32;
    let mut l922: i64 = 0i64;
    let mut l923: i32 = 0i32;
    let mut l924: i32 = 0i32;
    let mut l925: i64 = 0i64;
    let mut l926: i64 = 0i64;
    let mut l927: i32 = 0i32;
    let mut l928: i64 = 0i64;
    let mut l929: i32 = 0i32;
    let mut l930: i32 = 0i32;
    let mut l931: i32 = 0i32;
    let mut l932: i32 = 0i32;
    let mut l933: i32 = 0i32;
    let mut l934: i32 = 0i32;
    let mut l935: i32 = 0i32;
    let mut l936: i32 = 0i32;
    let mut l937: i32 = 0i32;
    let mut l938: i32 = 0i32;
    let mut l939: i64 = 0i64;
    let mut l940: i64 = 0i64;
    let mut l941: i32 = 0i32;
    let mut l942: i32 = 0i32;
    let mut l943: i32 = 0i32;
    let mut l944: i32 = 0i32;
    let mut l945: i32 = 0i32;
    let mut l946: i32 = 0i32;
    let mut l947: i32 = 0i32;
    let mut l948: i32 = 0i32;
    let mut l949: i32 = 0i32;
    let mut l950: i32 = 0i32;
    let mut l951: i32 = 0i32;
    let mut l952: i32 = 0i32;
    let mut l953: i32 = 0i32;
    let mut l954: i32 = 0i32;
    let mut l955: i32 = 0i32;
    let mut l956: i32 = 0i32;
    let mut l957: i32 = 0i32;
    let mut l958: i32 = 0i32;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut l961: i32 = 0i32;
    let mut l962: i32 = 0i32;
    let mut l963: i32 = 0i32;
    let mut l964: i32 = 0i32;
    let mut l965: i64 = 0i64;
    let mut l966: i32 = 0i32;
    let mut l967: i32 = 0i32;
    let mut l968: i64 = 0i64;
    let mut l969: i32 = 0i32;
    let mut l970: i64 = 0i64;
    let mut l971: i32 = 0i32;
    let mut l972: i32 = 0i32;
    let mut l973: i32 = 0i32;
    let mut l974: i32 = 0i32;
    let mut l975: i32 = 0i32;
    let mut l976: i32 = 0i32;
    let mut l977: i32 = 0i32;
    let mut l978: i32 = 0i32;
    let mut l979: i32 = 0i32;
    let mut l980: i32 = 0i32;
    let mut l981: i64 = 0i64;
    let mut l982: i64 = 0i64;
    let mut l983: i32 = 0i32;
    let mut l984: i64 = 0i64;
    let mut l985: i32 = 0i32;
    let mut l986: i32 = 0i32;
    let mut l987: i64 = 0i64;
    let mut l988: i32 = 0i32;
    let mut l989: i32 = 0i32;
    let mut l990: i64 = 0i64;
    let mut l991: i64 = 0i64;
    let mut l992: i32 = 0i32;
    let mut l993: i64 = 0i64;
    let mut l994: i32 = 0i32;
    let mut l995: i32 = 0i32;
    let mut l996: i32 = 0i32;
    let mut l997: i32 = 0i32;
    let mut l998: i32 = 0i32;
    let mut l999: i32 = 0i32;
    let mut l1000: i32 = 0i32;
    let mut l1001: i32 = 0i32;
    let mut l1002: i32 = 0i32;
    let mut l1003: i32 = 0i32;
    let mut l1004: i32 = 0i32;
    let mut l1005: i32 = 0i32;
    let mut l1006: i32 = 0i32;
    let mut l1007: i64 = 0i64;
    let mut l1008: i64 = 0i64;
    let mut l1009: i32 = 0i32;
    let mut l1010: i32 = 0i32;
    let mut l1011: i32 = 0i32;
    let mut l1012: i32 = 0i32;
    let mut l1013: i32 = 0i32;
    let mut l1014: i32 = 0i32;
    let mut l1015: i32 = 0i32;
    let mut l1016: i32 = 0i32;
    let mut l1017: i32 = 0i32;
    let mut l1018: i64 = 0i64;
    let mut l1019: i32 = 0i32;
    let mut l1020: i32 = 0i32;
    let mut l1021: i32 = 0i32;
    let mut l1022: i32 = 0i32;
    let mut l1023: i32 = 0i32;
    let mut l1024: i32 = 0i32;
    let mut l1025: i32 = 0i32;
    let mut l1026: i32 = 0i32;
    let mut l1027: i32 = 0i32;
    let mut l1028: i32 = 0i32;
    let mut l1029: i32 = 0i32;
    let mut l1030: i32 = 0i32;
    let mut l1031: i64 = 0i64;
    let mut l1032: i64 = 0i64;
    let mut l1033: i32 = 0i32;
    let mut l1034: i32 = 0i32;
    let mut l1035: i32 = 0i32;
    let mut l1036: i32 = 0i32;
    let mut l1037: i32 = 0i32;
    let mut l1038: i32 = 0i32;
    let mut l1039: i32 = 0i32;
    let mut l1040: i32 = 0i32;
    let mut l1041: i32 = 0i32;
    let mut l1042: i32 = 0i32;
    let mut l1043: i64 = 0i64;
    let mut l1044: i32 = 0i32;
    let mut l1045: i32 = 0i32;
    let mut l1046: i32 = 0i32;
    let mut l1047: i32 = 0i32;
    let mut l1048: i32 = 0i32;
    let mut l1049: i32 = 0i32;
    let mut l1050: i32 = 0i32;
    let mut l1051: i32 = 0i32;
    let mut l1052: i32 = 0i32;
    let mut l1053: i32 = 0i32;
    let mut l1054: i32 = 0i32;
    let mut l1055: i32 = 0i32;
    let mut l1056: i64 = 0i64;
    let mut l1057: i64 = 0i64;
    let mut l1058: i32 = 0i32;
    let mut l1059: i32 = 0i32;
    let mut l1060: i32 = 0i32;
    let mut l1061: i32 = 0i32;
    let mut l1062: i32 = 0i32;
    let mut l1063: i32 = 0i32;
    let mut l1064: i32 = 0i32;
    let mut l1065: i32 = 0i32;
    let mut l1066: i32 = 0i32;
    let mut l1067: i32 = 0i32;
    let mut l1068: i64 = 0i64;
    let mut l1069: i32 = 0i32;
    let mut l1070: i32 = 0i32;
    let mut l1071: i32 = 0i32;
    let mut l1072: i32 = 0i32;
    let mut l1073: i32 = 0i32;
    let mut l1074: i32 = 0i32;
    let mut l1075: i32 = 0i32;
    let mut l1076: i32 = 0i32;
    let mut l1077: i32 = 0i32;
    let mut l1078: i32 = 0i32;
    let mut l1079: i64 = 0i64;
    let mut l1080: i32 = 0i32;
    let mut l1081: i32 = 0i32;
    let mut l1082: i32 = 0i32;
    let mut l1083: i32 = 0i32;
    let mut l1084: i32 = 0i32;
    let mut l1085: i32 = 0i32;
    let mut l1086: i32 = 0i32;
    let mut l1087: i32 = 0i32;
    let mut l1088: i32 = 0i32;
    let mut l1089: i32 = 0i32;
    let mut l1090: i32 = 0i32;
    let mut l1091: i32 = 0i32;
    let mut l1092: i64 = 0i64;
    let mut l1093: i32 = 0i32;
    let mut l1094: i32 = 0i32;
    let mut l1095: i32 = 0i32;
    let mut l1096: i32 = 0i32;
    let mut l1097: i32 = 0i32;
    let mut l1098: i32 = 0i32;
    let mut l1099: i32 = 0i32;
    let mut l1100: i32 = 0i32;
    let mut l1101: i32 = 0i32;
    let mut l1102: i64 = 0i64;
    let mut l1103: i32 = 0i32;
    let mut l1104: i32 = 0i32;
    let mut l1105: i32 = 0i32;
    let mut l1106: i32 = 0i32;
    let mut l1107: i32 = 0i32;
    let mut l1108: i32 = 0i32;
    let mut l1109: i32 = 0i32;
    let mut l1110: i32 = 0i32;
    let mut l1111: i32 = 0i32;
    let mut l1112: i32 = 0i32;
    let mut l1113: i32 = 0i32;
    let mut l1114: i64 = 0i64;
    let mut l1115: i32 = 0i32;
    let mut l1116: i32 = 0i32;
    let mut l1117: i32 = 0i32;
    let mut l1118: i32 = 0i32;
    let mut l1119: i32 = 0i32;
    let mut l1120: i32 = 0i32;
    let mut l1121: i32 = 0i32;
    let mut l1122: i32 = 0i32;
    let mut l1123: i32 = 0i32;
    let mut l1124: i32 = 0i32;
    let mut l1125: i64 = 0i64;
    let mut l1126: i64 = 0i64;
    let mut l1127: i32 = 0i32;
    let mut l1128: i32 = 0i32;
    let mut l1129: i32 = 0i32;
    let mut l1130: i32 = 0i32;
    let mut l1131: i32 = 0i32;
    let mut l1132: i32 = 0i32;
    let mut l1133: i32 = 0i32;
    let mut l1134: i32 = 0i32;
    let mut l1135: i32 = 0i32;
    let mut l1136: i32 = 0i32;
    let mut l1137: i32 = 0i32;
    let mut l1138: i32 = 0i32;
    let mut l1139: i32 = 0i32;
    let mut l1140: i32 = 0i32;
    let mut l1141: i32 = 0i32;
    let mut l1142: i32 = 0i32;
    let mut l1143: i32 = 0i32;
    let mut l1144: i32 = 0i32;
    let mut l1145: i32 = 0i32;
    let mut l1146: i32 = 0i32;
    let mut l1147: i32 = 0i32;
    let mut l1148: i32 = 0i32;
    let mut l1149: i32 = 0i32;
    let mut l1150: i64 = 0i64;
    let mut l1151: i64 = 0i64;
    let mut l1152: i64 = 0i64;
    let mut l1153: i32 = 0i32;
    let mut l1154: i32 = 0i32;
    let mut l1155: i32 = 0i32;
    let mut l1156: i32 = 0i32;
    let mut l1157: i64 = 0i64;
    let mut l1158: i32 = 0i32;
    let mut l1159: i64 = 0i64;
    let mut l1160: i32 = 0i32;
    let mut l1161: i32 = 0i32;
    let mut l1162: i32 = 0i32;
    let mut l1163: i32 = 0i32;
    let mut l1164: i32 = 0i32;
    let mut l1165: i32 = 0i32;
    let mut l1166: i32 = 0i32;
    let mut l1167: i32 = 0i32;
    let mut l1168: i32 = 0i32;
    let mut l1169: i32 = 0i32;
    let mut l1170: i64 = 0i64;
    let mut l1171: i64 = 0i64;
    let mut l1172: i32 = 0i32;
    let mut l1173: i32 = 0i32;
    let mut l1174: i32 = 0i32;
    let mut l1175: i32 = 0i32;
    let mut l1176: i32 = 0i32;
    let mut l1177: i32 = 0i32;
    let mut l1178: i32 = 0i32;
    let mut l1179: i32 = 0i32;
    let mut l1180: i32 = 0i32;
    let mut l1181: i32 = 0i32;
    let mut l1182: i32 = 0i32;
    let mut l1183: i32 = 0i32;
    let mut l1184: i32 = 0i32;
    let mut l1185: i32 = 0i32;
    let mut l1186: i32 = 0i32;
    let mut l1187: i32 = 0i32;
    let mut l1188: i32 = 0i32;
    let mut l1189: i32 = 0i32;
    let mut l1190: i32 = 0i32;
    let mut l1191: i32 = 0i32;
    let mut l1192: i32 = 0i32;
    let mut l1193: i32 = 0i32;
    let mut l1194: i32 = 0i32;
    let mut l1195: i32 = 0i32;
    let mut l1196: i32 = 0i32;
    let mut l1197: i32 = 0i32;
    let mut l1198: i32 = 0i32;
    let mut l1199: i64 = 0i64;
    let mut l1200: i32 = 0i32;
    let mut l1201: i64 = 0i64;
    let mut l1202: i32 = 0i32;
    let mut l1203: i32 = 0i32;
    let mut l1204: i32 = 0i32;
    let mut l1205: i32 = 0i32;
    let mut l1206: i32 = 0i32;
    let mut l1207: i32 = 0i32;
    let mut l1208: i32 = 0i32;
    let mut l1209: i32 = 0i32;
    let mut l1210: i32 = 0i32;
    let mut l1211: i32 = 0i32;
    let mut l1212: i64 = 0i64;
    let mut l1213: i64 = 0i64;
    let mut l1214: i32 = 0i32;
    let mut l1215: i32 = 0i32;
    let mut l1216: i32 = 0i32;
    let mut l1217: i32 = 0i32;
    let mut l1218: i32 = 0i32;
    let mut l1219: i32 = 0i32;
    let mut l1220: i32 = 0i32;
    let mut l1221: i32 = 0i32;
    let mut l1222: i32 = 0i32;
    let mut l1223: i32 = 0i32;
    let mut l1224: i32 = 0i32;
    let mut l1225: i32 = 0i32;
    let mut l1226: i32 = 0i32;
    let mut l1227: i32 = 0i32;
    let mut l1228: i32 = 0i32;
    let mut l1229: i32 = 0i32;
    let mut l1230: i32 = 0i32;
    let mut l1231: i32 = 0i32;
    let mut l1232: i32 = 0i32;
    let mut l1233: i32 = 0i32;
    let mut l1234: i32 = 0i32;
    let mut l1235: i32 = 0i32;
    let mut l1236: i32 = 0i32;
    let mut l1237: i32 = 0i32;
    let mut l1238: i64 = 0i64;
    let mut l1239: i32 = 0i32;
    let mut l1240: i32 = 0i32;
    let mut l1241: i32 = 0i32;
    let mut l1242: i32 = 0i32;
    let mut l1243: i32 = 0i32;
    let mut l1244: i32 = 0i32;
    let mut l1245: i32 = 0i32;
    let mut l1246: i32 = 0i32;
    let mut l1247: i32 = 0i32;
    let mut l1248: i32 = 0i32;
    let mut l1249: i64 = 0i64;
    let mut l1250: i64 = 0i64;
    let mut l1251: i32 = 0i32;
    let mut l1252: i32 = 0i32;
    let mut l1253: i32 = 0i32;
    let mut l1254: i32 = 0i32;
    let mut l1255: i32 = 0i32;
    let mut l1256: i32 = 0i32;
    let mut l1257: i32 = 0i32;
    let mut l1258: i32 = 0i32;
    let mut l1259: i32 = 0i32;
    let mut l1260: i32 = 0i32;
    let mut l1261: i32 = 0i32;
    let mut l1262: i32 = 0i32;
    let mut l1263: i32 = 0i32;
    let mut l1264: i32 = 0i32;
    let mut l1265: i32 = 0i32;
    let mut l1266: i32 = 0i32;
    let mut l1267: i32 = 0i32;
    let mut l1268: i32 = 0i32;
    let mut l1269: i32 = 0i32;
    let mut l1270: i32 = 0i32;
    let mut l1271: i32 = 0i32;
    let mut l1272: i32 = 0i32;
    let mut l1273: i32 = 0i32;
    let mut l1274: i32 = 0i32;
    let mut l1275: i32 = 0i32;
    let mut l1276: i32 = 0i32;
    let mut l1277: i32 = 0i32;
    let mut l1278: i32 = 0i32;
    let mut l1279: i64 = 0i64;
    let mut l1280: i32 = 0i32;
    let mut l1281: i64 = 0i64;
    let mut l1282: i32 = 0i32;
    let mut l1283: i32 = 0i32;
    let mut l1284: i32 = 0i32;
    let mut l1285: i32 = 0i32;
    let mut l1286: i32 = 0i32;
    let mut l1287: i32 = 0i32;
    let mut l1288: i32 = 0i32;
    let mut l1289: i32 = 0i32;
    let mut l1290: i32 = 0i32;
    let mut l1291: i32 = 0i32;
    let mut l1292: i64 = 0i64;
    let mut l1293: i64 = 0i64;
    let mut l1294: i32 = 0i32;
    let mut l1295: i32 = 0i32;
    let mut l1296: i32 = 0i32;
    let mut l1297: i32 = 0i32;
    let mut l1298: i32 = 0i32;
    let mut l1299: i32 = 0i32;
    let mut l1300: i32 = 0i32;
    let mut l1301: i32 = 0i32;
    let mut l1302: i32 = 0i32;
    let mut l1303: i32 = 0i32;
    let mut l1304: i32 = 0i32;
    let mut l1305: i32 = 0i32;
    let mut l1306: i32 = 0i32;
    let mut l1307: i32 = 0i32;
    let mut l1308: i32 = 0i32;
    let mut l1309: i32 = 0i32;
    let mut l1310: i32 = 0i32;
    let mut l1311: i32 = 0i32;
    let mut l1312: i32 = 0i32;
    let mut l1313: i32 = 0i32;
    let mut l1314: i32 = 0i32;
    let mut l1315: i32 = 0i32;
    let mut l1316: i32 = 0i32;
    let mut l1317: i32 = 0i32;
    let mut l1318: i32 = 0i32;
    let mut l1319: i32 = 0i32;
    let mut l1320: i32 = 0i32;
    let mut l1321: i32 = 0i32;
    let mut l1322: i32 = 0i32;
    let mut l1323: i32 = 0i32;
    let mut l1324: i32 = 0i32;
    let mut l1325: i32 = 0i32;
    let mut l1326: i32 = 0i32;
    let mut l1327: i32 = 0i32;
    let mut l1328: i32 = 0i32;
    let mut l1329: i32 = 0i32;
    let mut l1330: i32 = 0i32;
    let mut l1331: i32 = 0i32;
    let mut l1332: i32 = 0i32;
    let mut l1333: i64 = 0i64;
    let mut l1334: i64 = 0i64;
    let mut l1335: i32 = 0i32;
    let mut l1336: i32 = 0i32;
    let mut l1337: i32 = 0i32;
    let mut l1338: i32 = 0i32;
    let mut l1339: i32 = 0i32;
    let mut l1340: i32 = 0i32;
    let mut l1341: i32 = 0i32;
    let mut l1342: i32 = 0i32;
    let mut l1343: i32 = 0i32;
    let mut l1344: i32 = 0i32;
    let mut l1345: i32 = 0i32;
    let mut l1346: i32 = 0i32;
    let mut l1347: i64 = 0i64;
    let mut l1348: i32 = 0i32;
    let mut l1349: i32 = 0i32;
    let mut l1350: i32 = 0i32;
    let mut l1351: i32 = 0i32;
    let mut l1352: i32 = 0i32;
    let mut l1353: i32 = 0i32;
    let mut l1354: i32 = 0i32;
    let mut l1355: i32 = 0i32;
    let mut l1356: i32 = 0i32;
    let mut l1357: i32 = 0i32;
    let mut l1358: i32 = 0i32;
    let mut l1359: i32 = 0i32;
    let mut l1360: i32 = 0i32;
    let mut l1361: i32 = 0i32;
    let mut l1362: i64 = 0i64;
    let mut l1363: i32 = 0i32;
    let mut l1364: i32 = 0i32;
    let mut l1365: i32 = 0i32;
    let mut l1366: i32 = 0i32;
    let mut l1367: i32 = 0i32;
    let mut l1368: i32 = 0i32;
    let mut l1369: i32 = 0i32;
    let mut l1370: i32 = 0i32;
    let mut l1371: i32 = 0i32;
    let mut l1372: i32 = 0i32;
    let mut l1373: i32 = 0i32;
    let mut l1374: i64 = 0i64;
    let mut l1375: i64 = 0i64;
    let mut l1376: i32 = 0i32;
    let mut l1377: i32 = 0i32;
    let mut l1378: i32 = 0i32;
    let mut l1379: i32 = 0i32;
    let mut l1380: i32 = 0i32;
    let mut l1381: i32 = 0i32;
    let mut l1382: i32 = 0i32;
    let mut l1383: i32 = 0i32;
    let mut l1384: i32 = 0i32;
    let mut l1385: i32 = 0i32;
    let mut l1386: i32 = 0i32;
    let mut l1387: i32 = 0i32;
    let mut l1388: i64 = 0i64;
    let mut l1389: i32 = 0i32;
    let mut l1390: i32 = 0i32;
    let mut l1391: i32 = 0i32;
    let mut l1392: i32 = 0i32;
    let mut l1393: i32 = 0i32;
    let mut l1394: i32 = 0i32;
    let mut l1395: i32 = 0i32;
    let mut l1396: i32 = 0i32;
    let mut l1397: i32 = 0i32;
    let mut l1398: i32 = 0i32;
    let mut l1399: i32 = 0i32;
    let mut l1400: i32 = 0i32;
    let mut l1401: i32 = 0i32;
    let mut l1402: i32 = 0i32;
    let mut l1403: i64 = 0i64;
    let mut l1404: i64 = 0i64;
    let mut l1405: i32 = 0i32;
    let mut l1406: i32 = 0i32;
    let mut l1407: i32 = 0i32;
    let mut l1408: i32 = 0i32;
    let mut l1409: i32 = 0i32;
    let mut l1410: i32 = 0i32;
    let mut l1411: i32 = 0i32;
    let mut l1412: i32 = 0i32;
    let mut l1413: i32 = 0i32;
    let mut l1414: i32 = 0i32;
    let mut l1415: i32 = 0i32;
    let mut l1416: i32 = 0i32;
    let mut l1417: i64 = 0i64;
    let mut l1418: i32 = 0i32;
    let mut l1419: i32 = 0i32;
    let mut l1420: i32 = 0i32;
    let mut l1421: i32 = 0i32;
    let mut l1422: i32 = 0i32;
    let mut l1423: i32 = 0i32;
    let mut l1424: i32 = 0i32;
    let mut l1425: i32 = 0i32;
    let mut l1426: i32 = 0i32;
    let mut l1427: i32 = 0i32;
    let mut l1428: i32 = 0i32;
    let mut l1429: i32 = 0i32;
    let mut l1430: i32 = 0i32;
    let mut l1431: i32 = 0i32;
    let mut l1432: i32 = 0i32;
    let mut l1433: i32 = 0i32;
    let mut l1434: i32 = 0i32;
    let mut l1435: i32 = 0i32;
    let mut l1436: i32 = 0i32;
    let mut l1437: i32 = 0i32;
    let mut l1438: i32 = 0i32;
    let mut l1439: i32 = 0i32;
    let mut l1440: i64 = 0i64;
    let mut l1441: i64 = 0i64;
    let mut l1442: i32 = 0i32;
    let mut l1443: i32 = 0i32;
    let mut l1444: i32 = 0i32;
    let mut l1445: i32 = 0i32;
    let mut l1446: i32 = 0i32;
    let mut l1447: i32 = 0i32;
    let mut l1448: i32 = 0i32;
    let mut l1449: i32 = 0i32;
    let mut l1450: i32 = 0i32;
    let mut l1451: i32 = 0i32;
    let mut l1452: i32 = 0i32;
    let mut l1453: i32 = 0i32;
    let mut l1454: i64 = 0i64;
    let mut l1455: i32 = 0i32;
    let mut l1456: i32 = 0i32;
    let mut l1457: i32 = 0i32;
    let mut l1458: i32 = 0i32;
    let mut l1459: i32 = 0i32;
    let mut l1460: i32 = 0i32;
    let mut l1461: i32 = 0i32;
    let mut l1462: i32 = 0i32;
    let mut l1463: i32 = 0i32;
    let mut l1464: i32 = 0i32;
    let mut l1465: i32 = 0i32;
    let mut l1466: i32 = 0i32;
    let mut l1467: i32 = 0i32;
    let mut l1468: i32 = 0i32;
    let mut l1469: i64 = 0i64;
    let mut l1470: i32 = 0i32;
    let mut l1471: i32 = 0i32;
    let mut l1472: i32 = 0i32;
    let mut l1473: i32 = 0i32;
    let mut l1474: i32 = 0i32;
    let mut l1475: i32 = 0i32;
    let mut l1476: i32 = 0i32;
    let mut l1477: i32 = 0i32;
    let mut l1478: i32 = 0i32;
    let mut l1479: i32 = 0i32;
    let mut l1480: i32 = 0i32;
    let mut l1481: i64 = 0i64;
    let mut l1482: i64 = 0i64;
    let mut l1483: i32 = 0i32;
    let mut l1484: i32 = 0i32;
    let mut l1485: i32 = 0i32;
    let mut l1486: i32 = 0i32;
    let mut l1487: i32 = 0i32;
    let mut l1488: i32 = 0i32;
    let mut l1489: i32 = 0i32;
    let mut l1490: i32 = 0i32;
    let mut l1491: i32 = 0i32;
    let mut l1492: i32 = 0i32;
    let mut l1493: i32 = 0i32;
    let mut l1494: i32 = 0i32;
    let mut l1495: i64 = 0i64;
    let mut l1496: i32 = 0i32;
    let mut l1497: i32 = 0i32;
    let mut l1498: i32 = 0i32;
    let mut l1499: i32 = 0i32;
    let mut l1500: i32 = 0i32;
    let mut l1501: i32 = 0i32;
    let mut l1502: i32 = 0i32;
    let mut l1503: i32 = 0i32;
    let mut l1504: i32 = 0i32;
    let mut l1505: i32 = 0i32;
    let mut l1506: i32 = 0i32;
    let mut l1507: i32 = 0i32;
    let mut l1508: i32 = 0i32;
    let mut l1509: i32 = 0i32;
    let mut l1510: i64 = 0i64;
    let mut l1511: i64 = 0i64;
    let mut l1512: i32 = 0i32;
    let mut l1513: i32 = 0i32;
    let mut l1514: i32 = 0i32;
    let mut l1515: i32 = 0i32;
    let mut l1516: i32 = 0i32;
    let mut l1517: i32 = 0i32;
    let mut l1518: i32 = 0i32;
    let mut l1519: i32 = 0i32;
    let mut l1520: i32 = 0i32;
    let mut l1521: i32 = 0i32;
    let mut l1522: i32 = 0i32;
    let mut l1523: i32 = 0i32;
    let mut l1524: i64 = 0i64;
    let mut l1525: i32 = 0i32;
    let mut l1526: i32 = 0i32;
    let mut l1527: i32 = 0i32;
    let mut l1528: i32 = 0i32;
    let mut l1529: i32 = 0i32;
    let mut l1530: i32 = 0i32;
    let mut l1531: i32 = 0i32;
    let mut l1532: i32 = 0i32;
    let mut l1533: i32 = 0i32;
    let mut l1534: i32 = 0i32;
    let mut l1535: i32 = 0i32;
    let mut l1536: i32 = 0i32;
    let mut l1537: i32 = 0i32;
    let mut l1538: i32 = 0i32;
    let mut l1539: i32 = 0i32;
    let mut l1540: i32 = 0i32;
    let mut l1541: i32 = 0i32;
    let mut l1542: i32 = 0i32;
    let mut l1543: i32 = 0i32;
    let mut l1544: i32 = 0i32;
    let mut l1545: i32 = 0i32;
    let mut l1546: i32 = 0i32;
    let mut l1547: i32 = 0i32;
    let mut l1548: i32 = 0i32;
    let mut l1549: i32 = 0i32;
    let mut l1550: i32 = 0i32;
    let mut l1551: i64 = 0i64;
    let mut l1552: i32 = 0i32;
    let mut l1553: i32 = 0i32;
    let mut l1554: i32 = 0i32;
    let mut l1555: i64 = 0i64;
    let mut l1556: i64 = 0i64;
    let mut l1557: i64 = 0i64;
    let mut l1558: i64 = 0i64;
    let mut l1559: i32 = 0i32;
    let mut l1560: i32 = 0i32;
    let mut l1561: i32 = 0i32;
    let mut l1562: i32 = 0i32;
    let mut l1563: i32 = 0i32;
    let mut l1564: i32 = 0i32;
    let mut l1565: i32 = 0i32;
    let mut l1566: i32 = 0i32;
    let mut l1567: i32 = 0i32;
    let mut l1568: i32 = 0i32;
    let mut l1569: i32 = 0i32;
    let mut l1570: i64 = 0i64;
    let mut l1571: i32 = 0i32;
    let mut l1572: i32 = 0i32;
    let mut l1573: i32 = 0i32;
    let mut l1574: i32 = 0i32;
    let mut l1575: i32 = 0i32;
    let mut l1576: i32 = 0i32;
    let mut l1577: i32 = 0i32;
    let mut l1578: i32 = 0i32;
    let mut l1579: i32 = 0i32;
    let mut l1580: i32 = 0i32;
    let mut l1581: i32 = 0i32;
    let mut l1582: i32 = 0i32;
    let mut l1583: i32 = 0i32;
    let mut l1584: i64 = 0i64;
    let mut l1585: i64 = 0i64;
    let mut l1586: i32 = 0i32;
    let mut l1587: i32 = 0i32;
    let mut l1588: i32 = 0i32;
    let mut l1589: i32 = 0i32;
    let mut l1590: i32 = 0i32;
    let mut l1591: i32 = 0i32;
    let mut l1592: i32 = 0i32;
    let mut l1593: i32 = 0i32;
    let mut l1594: i32 = 0i32;
    let mut l1595: i64 = 0i64;
    let mut l1596: i64 = 0i64;
    let mut l1597: i32 = 0i32;
    let mut l1598: i32 = 0i32;
    let mut l1599: i32 = 0i32;
    let mut l1600: i32 = 0i32;
    let mut l1601: i32 = 0i32;
    let mut l1602: i32 = 0i32;
    let mut l1603: i32 = 0i32;
    let mut l1604: i32 = 0i32;
    let mut l1605: i32 = 0i32;
    let mut l1606: i32 = 0i32;
    let mut l1607: i64 = 0i64;
    let mut l1608: i32 = 0i32;
    let mut l1609: i32 = 0i32;
    let mut l1610: i32 = 0i32;
    let mut l1611: i32 = 0i32;
    let mut l1612: i32 = 0i32;
    let mut l1613: i32 = 0i32;
    let mut l1614: i32 = 0i32;
    let mut l1615: i32 = 0i32;
    let mut l1616: i32 = 0i32;
    let mut l1617: i32 = 0i32;
    let mut l1618: i64 = 0i64;
    let mut l1619: i64 = 0i64;
    let mut l1620: i32 = 0i32;
    let mut l1621: i32 = 0i32;
    let mut l1622: i32 = 0i32;
    let mut l1623: i32 = 0i32;
    let mut l1624: i32 = 0i32;
    let mut l1625: i32 = 0i32;
    let mut l1626: i32 = 0i32;
    let mut l1627: i32 = 0i32;
    let mut l1628: i32 = 0i32;
    let mut l1629: i32 = 0i32;
    let mut l1630: i32 = 0i32;
    let mut l1631: i32 = 0i32;
    let mut l1632: i32 = 0i32;
    let mut l1633: i32 = 0i32;
    let mut l1634: i32 = 0i32;
    let mut l1635: i32 = 0i32;
    let mut l1636: i32 = 0i32;
    let mut l1637: i32 = 0i32;
    let mut l1638: i32 = 0i32;
    let mut l1639: i32 = 0i32;
    let mut l1640: i32 = 0i32;
    let mut l1641: i32 = 0i32;
    let mut l1642: i32 = 0i32;
    let mut l1643: i32 = 0i32;
    let mut l1644: i64 = 0i64;
    let mut l1645: i64 = 0i64;
    let mut l1646: i32 = 0i32;
    let mut l1647: i32 = 0i32;
    let mut l1648: i32 = 0i32;
    let mut l1649: i32 = 0i32;
    let mut l1650: i32 = 0i32;
    let mut l1651: i32 = 0i32;
    let mut l1652: i32 = 0i32;
    let mut l1653: i32 = 0i32;
    let mut l1654: i32 = 0i32;
    let mut l1655: i64 = 0i64;
    let mut l1656: i32 = 0i32;
    let mut l1657: i32 = 0i32;
    let mut l1658: i32 = 0i32;
    let mut l1659: i32 = 0i32;
    let mut l1660: i32 = 0i32;
    let mut l1661: i32 = 0i32;
    let mut l1662: i32 = 0i32;
    let mut l1663: i32 = 0i32;
    let mut l1664: i32 = 0i32;
    let mut l1665: i32 = 0i32;
    let mut l1666: i64 = 0i64;
    let mut l1667: i32 = 0i32;
    let mut l1668: i32 = 0i32;
    let mut l1669: i32 = 0i32;
    let mut l1670: i32 = 0i32;
    let mut l1671: i32 = 0i32;
    let mut l1672: i32 = 0i32;
    let mut l1673: i32 = 0i32;
    let mut l1674: i32 = 0i32;
    let mut l1675: i32 = 0i32;
    let mut l1676: i32 = 0i32;
    let mut l1677: i64 = 0i64;
    let mut l1678: i64 = 0i64;
    let mut l1679: i32 = 0i32;
    let mut l1680: i32 = 0i32;
    let mut l1681: i32 = 0i32;
    let mut l1682: i32 = 0i32;
    let mut l1683: i32 = 0i32;
    let mut l1684: i32 = 0i32;
    let mut l1685: i32 = 0i32;
    let mut l1686: i32 = 0i32;
    let mut l1687: i32 = 0i32;
    let mut l1688: i32 = 0i32;
    let mut l1689: i32 = 0i32;
    let mut l1690: i32 = 0i32;
    let mut l1691: i32 = 0i32;
    let mut l1692: i32 = 0i32;
    let mut l1693: i32 = 0i32;
    let mut l1694: i32 = 0i32;
    let mut l1695: i32 = 0i32;
    let mut l1696: i32 = 0i32;
    let mut l1697: i32 = 0i32;
    let mut l1698: i32 = 0i32;
    let mut l1699: i32 = 0i32;
    let mut l1700: i32 = 0i32;
    let mut l1701: i32 = 0i32;
    let mut l1702: i32 = 0i32;
    let mut l1703: i32 = 0i32;
    let mut l1704: i32 = 0i32;
    let mut l1705: i32 = 0i32;
    let mut l1706: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l9 = s_i32_0;
    l10 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l12 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l14 = l15;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l19, 64i64, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l21, 64i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l23, 64i64, host)?;
    l22 = s_i32_0;
    l24 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    l26 = s_i32_0;
    l27 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l27, l26) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
            l28 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l28, 28u32)?;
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
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l33, host)?;
                            l34 = s_i64_0;
                            l35 = l34;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                            'blk_8: {
                                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l36 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l35, host)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                    s_i32_0 = l38;
                                } else {
                                    l39 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                    l41 = l40;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                                    s_i32_0 = l42;
                                }
                            }
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = l44;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                    s_i32_0 = l45;
                                }
                            }
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l46, l33, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l47 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l47, l46, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l47, l33, host)?;
                                    l48 = l34;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l47, host)?;
                                    l49 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l48, l49, host)?;
                                            l50 = 1i32;
                                            l51 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l52 = s_i32_0;
                                            ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                                            ops::i32_store8(vm, 0, l52, 1u32, l51)?;
                                            s_i32_0 = l52;
                                        } else {
                                            l53 = 0i32;
                                            l54 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l55 = s_i32_0;
                                            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
                                            ops::i32_store8(vm, 0, l55, 1u32, l54)?;
                                            s_i32_0 = l55;
                                        }
                                    }
                                    l56 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 1u32)?;
                                            l57 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                            l58 = l34;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l58, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l59 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l22, l58, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                    s_i32_0 = l61;
                                } else {
                                    l62 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    l64 = l63;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store8(vm, 0, l65, 0u32, l62)?;
                                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                                    s_i32_0 = l65;
                                }
                            }
                            l66 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = l67;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    s_i32_0 = l68;
                                }
                            }
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l69, l33, host)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l70 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l70, l69, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l70, l33, host)?;
                                    l71 = l34;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l70, host)?;
                                    l72 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    'blk_16: {
                                        if ops::i64_lt_u(l71, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l22, l71, l72, host)?;
                                            l73 = 1i32;
                                            l74 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l75 = s_i32_0;
                                            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                                            ops::i32_store8(vm, 0, l75, 1u32, l74)?;
                                            s_i32_0 = l75;
                                        } else {
                                            l76 = 0i32;
                                            l77 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l78 = s_i32_0;
                                            ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                                            ops::i32_store8(vm, 0, l78, 1u32, l77)?;
                                            s_i32_0 = l78;
                                        }
                                    }
                                    l79 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 1u32)?;
                                            l80 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l28, 20u32)?;
                l81 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                l82 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                l83 = s_i32_0;
                l84 = 0i32;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l84, l83) != 0 {
                            break 'blk_18;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l82, ops::i32_mul(l84, 4i32)), 0u32)?;
                        l85 = s_i32_0;
                        'blk_20: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l85, host)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l85, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l85, host)?;
                                } else {
                                }
                            }
                        }
                        l84 = ops::i32_add(l84, 1i32);
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l28, 32u32)?;
                l86 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                l87 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                l88 = s_i32_0;
                l89 = 0i32;
                'blk_22: {
                    'blk_23: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l89, l88) != 0 {
                            break 'blk_22;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                        l90 = s_i32_0;
                        'blk_24: {
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l90, host)?;
                            l91 = s_i64_0;
                            l92 = l91;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                            'blk_25: {
                                if ops::i64_lt_u(l92, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l93 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l92, host)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                    s_i32_0 = l95;
                                } else {
                                    l96 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store8(vm, 0, l99, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l99, 4u32, l98)?;
                                    s_i32_0 = l99;
                                }
                            }
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = l101;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    s_i32_0 = l102;
                                }
                            }
                            l103 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l103, l90, host)?;
                            'blk_27: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l104 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l104, l103, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l104, l90, host)?;
                                    l105 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l104, host)?;
                                    l106 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                    'blk_28: {
                                        if ops::i64_lt_u(l105, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l105, l106, host)?;
                                            l107 = 1i32;
                                            l108 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l109 = s_i32_0;
                                            ops::i32_store8(vm, 0, l109, 0u32, l107)?;
                                            ops::i32_store8(vm, 0, l109, 1u32, l108)?;
                                            s_i32_0 = l109;
                                        } else {
                                            l110 = 0i32;
                                            l111 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l112 = s_i32_0;
                                            ops::i32_store8(vm, 0, l112, 0u32, l110)?;
                                            ops::i32_store8(vm, 0, l112, 1u32, l111)?;
                                            s_i32_0 = l112;
                                        }
                                    }
                                    l113 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 0u32)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l113, 1u32)?;
                                            l114 = s_i32_0;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l90, host)?;
                                } else {
                                }
                            }
                        }
                        l89 = ops::i32_add(l89, 1i32);
                        continue 'blk_23;
                        break 'blk_23;
                    }
                }
            }
            l27 = ops::i32_add(l27, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l22, host)?;
    l115 = s_i32_0;
    l116 = 0i64;
    l117 = 0i64;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_32: {
                if ops::i64_lt_u(l116, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l117, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_30;
            }
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l116, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_33;
                    }
                    l118 = l116;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    'blk_35: {
                        if ops::i64_lt_u(l118, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l119 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l118, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store8(vm, 0, l121, 0u32, l119)?;
                            ops::i32_store(vm, 0, l121, 4u32, l120)?;
                            s_i32_0 = l121;
                        } else {
                            l122 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                            l124 = l123;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l122)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        }
                    }
                    l126 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                            l127 = s_i32_0;
                            s_i32_0 = l127;
                        } else {
                            break 'blk_33;
                        }
                    }
                    l128 = s_i32_0;
                    l116 = ops::i64_add(l116, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l12, l128, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            continue 'blk_34;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l12, l128, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l128, host)?;
                    l129 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l10, l129, l2, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 4u32)?;
                    'blk_38: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l131 = l10;
                            l132 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l130, 12u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l134 = s_i32_0;
                            ops::i32_store(vm, 0, l134, 0u32, l131)?;
                            ops::i32_store8(vm, 0, l134, 4u32, l132)?;
                            ops::i32_store(vm, 0, l134, 8u32, l133)?;
                            l135 = l134;
                            return Ok(l135);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l130, 8u32)?;
                    l136 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                    l137 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
                    l138 = s_i32_0;
                    l139 = 0i32;
                    'blk_39: {
                        'blk_40: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l139, l138) != 0 {
                                break 'blk_39;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l137, ops::i32_mul(l139, 4i32)), 0u32)?;
                            l140 = s_i32_0;
                            'blk_41: {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l140, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l140, 28u32)?;
                                l141 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l141, 0u32)?;
                                l142 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                                l143 = s_i32_0;
                                l144 = 0i32;
                                'blk_42: {
                                    'blk_43: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l144, l143) != 0 {
                                            break 'blk_42;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l142, ops::i32_mul(l144, 4i32)), 0u32)?;
                                        l145 = s_i32_0;
                                        'blk_44: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l145, host)?;
                                            l146 = s_i64_0;
                                            l147 = l146;
                                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                            'blk_45: {
                                                if ops::i64_lt_u(l147, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l148 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l147, host)?;
                                                    l149 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l150 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l150, 0u32, l148)?;
                                                    ops::i32_store(vm, 0, l150, 4u32, l149)?;
                                                    s_i32_0 = l150;
                                                } else {
                                                    l151 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l152 = s_i32_0;
                                                    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                                    ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                                    l153 = l152;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l154 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l154, 0u32, l151)?;
                                                    ops::i32_store(vm, 0, l154, 4u32, l153)?;
                                                    s_i32_0 = l154;
                                                }
                                            }
                                            l155 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
                                            'blk_46: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l155, 4u32)?;
                                                    l156 = s_i32_0;
                                                    s_i32_0 = l156;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l157 = s_i32_0;
                                                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                                                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                                                    s_i32_0 = l157;
                                                }
                                            }
                                            l158 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l158, l145, host)?;
                                            'blk_47: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l158, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l159 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l159, l158, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l159, l145, host)?;
                                                    l160 = l146;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l159, host)?;
                                                    l161 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                                    'blk_48: {
                                                        if ops::i64_lt_u(l160, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l160, l161, host)?;
                                                            l162 = 1i32;
                                                            l163 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l164 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l164, 0u32, l162)?;
                                                            ops::i32_store8(vm, 0, l164, 1u32, l163)?;
                                                            s_i32_0 = l164;
                                                        } else {
                                                            l165 = 0i32;
                                                            l166 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l167 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l167, 0u32, l165)?;
                                                            ops::i32_store8(vm, 0, l167, 1u32, l166)?;
                                                            s_i32_0 = l167;
                                                        }
                                                    }
                                                    l168 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l168, 0u32)?;
                                                    'blk_49: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 1u32)?;
                                                            l169 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l144 = ops::i32_add(l144, 1i32);
                                        continue 'blk_43;
                                        break 'blk_43;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l140, 20u32)?;
                                l170 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
                                l171 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
                                l172 = s_i32_0;
                                l173 = 0i32;
                                'blk_50: {
                                    'blk_51: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l173, l172) != 0 {
                                            break 'blk_50;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l171, ops::i32_mul(l173, 4i32)), 0u32)?;
                                        l174 = s_i32_0;
                                        'blk_52: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l174, host)?;
                                            'blk_53: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l174, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l174, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l173 = ops::i32_add(l173, 1i32);
                                        continue 'blk_51;
                                        break 'blk_51;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l140, 32u32)?;
                                l175 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                                l176 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                                l177 = s_i32_0;
                                l178 = 0i32;
                                'blk_54: {
                                    'blk_55: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l178, l177) != 0 {
                                            break 'blk_54;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                                        l179 = s_i32_0;
                                        'blk_56: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l179, host)?;
                                            l180 = s_i64_0;
                                            l181 = l180;
                                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            'blk_57: {
                                                if ops::i64_lt_u(l181, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l182 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l181, host)?;
                                                    l183 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l184, 0u32, l182)?;
                                                    ops::i32_store(vm, 0, l184, 4u32, l183)?;
                                                    s_i32_0 = l184;
                                                } else {
                                                    l185 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l186 = s_i32_0;
                                                    ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                                                    ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                                                    l187 = l186;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l188 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l188, 0u32, l185)?;
                                                    ops::i32_store(vm, 0, l188, 4u32, l187)?;
                                                    s_i32_0 = l188;
                                                }
                                            }
                                            l189 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 0u32)?;
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
                                                    l190 = s_i32_0;
                                                    s_i32_0 = l190;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l191 = s_i32_0;
                                                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                                    s_i32_0 = l191;
                                                }
                                            }
                                            l192 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l192, l179, host)?;
                                            'blk_59: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l192, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l193 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l193, l192, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l193, l179, host)?;
                                                    l194 = l180;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l193, host)?;
                                                    l195 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                                    'blk_60: {
                                                        if ops::i64_lt_u(l194, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l194, l195, host)?;
                                                            l196 = 1i32;
                                                            l197 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l198 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l198, 0u32, l196)?;
                                                            ops::i32_store8(vm, 0, l198, 1u32, l197)?;
                                                            s_i32_0 = l198;
                                                        } else {
                                                            l199 = 0i32;
                                                            l200 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l201 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l201, 0u32, l199)?;
                                                            ops::i32_store8(vm, 0, l201, 1u32, l200)?;
                                                            s_i32_0 = l201;
                                                        }
                                                    }
                                                    l202 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l202, 0u32)?;
                                                    'blk_61: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l202, 1u32)?;
                                                            l203 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l179, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l178 = ops::i32_add(l178, 1i32);
                                        continue 'blk_55;
                                        break 'blk_55;
                                    }
                                }
                            }
                            l139 = ops::i32_add(l139, 1i32);
                            continue 'blk_40;
                            break 'blk_40;
                        }
                    }
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_62: {
                if ops::i64_lt_u(l117, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l204 = l117;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    'blk_63: {
                        if ops::i64_lt_u(l204, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l205 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l204, host)?;
                            l206 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l207 = s_i32_0;
                            ops::i32_store8(vm, 0, l207, 0u32, l205)?;
                            ops::i32_store(vm, 0, l207, 4u32, l206)?;
                            s_i32_0 = l207;
                        } else {
                            l208 = 0i32;
                            l209 = 0i64;
                            l210 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l211 = s_i32_0;
                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                            l212 = l211;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l213 = s_i32_0;
                            ops::i32_store8(vm, 0, l213, 0u32, l208)?;
                            ops::i32_store(vm, 0, l213, 4u32, l212)?;
                            s_i32_0 = l213;
                        }
                    }
                    l214 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
                    'blk_64: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l214, 4u32)?;
                            l215 = s_i32_0;
                            s_i32_0 = l215;
                        } else {
                            l216 = 0i64;
                            l217 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l218 = s_i32_0;
                            ops::i64_store(vm, 0, l218, 0u32, l216)?;
                            ops::i64_store(vm, 0, l218, 8u32, l217)?;
                            s_i32_0 = l218;
                        }
                    }
                    l219 = s_i32_0;
                    l117 = ops::i64_add(l117, 1i64);
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l219, host)?;
                    l220 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    'blk_65: {
                        if ops::i64_lt_u(l220, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l221 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l220, host)?;
                            l222 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l223 = s_i32_0;
                            ops::i32_store8(vm, 0, l223, 0u32, l221)?;
                            ops::i32_store(vm, 0, l223, 4u32, l222)?;
                            s_i32_0 = l223;
                        } else {
                            l224 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l225 = s_i32_0;
                            ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                            ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                            l226 = l225;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l227 = s_i32_0;
                            ops::i32_store8(vm, 0, l227, 0u32, l224)?;
                            ops::i32_store(vm, 0, l227, 4u32, l226)?;
                            s_i32_0 = l227;
                        }
                    }
                    l228 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l228, 0u32)?;
                    'blk_66: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l228, 4u32)?;
                            l229 = s_i32_0;
                            s_i32_0 = l229;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l230 = s_i32_0;
                            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                            ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                            s_i32_0 = l230;
                        }
                    }
                    l231 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l231, l219, host)?;
                    'blk_67: {
                        if s_i32_0 != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l219, host)?;
                    l232 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l10, l232, host)?;
                    l233 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l233, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l233, 4u32)?;
                    'blk_68: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l234 = l10;
                            l235 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l233, 12u32)?;
                            l236 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l237 = s_i32_0;
                            ops::i32_store(vm, 0, l237, 0u32, l234)?;
                            ops::i32_store8(vm, 0, l237, 4u32, l235)?;
                            ops::i32_store(vm, 0, l237, 8u32, l236)?;
                            l238 = l237;
                            return Ok(l238);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l233, 5u32)?;
                    'blk_69: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l233, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
                            l239 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l239, host)?;
                            'blk_70: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l239, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l239, host)?;
                                } else {
                                }
                            }
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l10, l232, l2, host)?;
                    l240 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l240, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l240, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 2i32, host)?;
                    'blk_71: {
                        if s_i32_0 != 0 {
                            l241 = l10;
                            l242 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l240, 8u32)?;
                            l243 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l244 = s_i32_0;
                            ops::i32_store(vm, 0, l244, 0u32, l241)?;
                            ops::i32_store8(vm, 0, l244, 4u32, l242)?;
                            ops::i32_store(vm, 0, l244, 8u32, l243)?;
                            l245 = l244;
                            return Ok(l245);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l240, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 1i32, host)?;
                    'blk_72: {
                        if s_i32_0 != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l240, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 22usize, l232, l219, s_i32_2, l2, 0i32, host)?;
                    l246 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l246, 0u32)?;
                    vm.deduct_1(host)?;
                    'blk_73: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l246, 4u32)?;
                    l247 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l247, 0u32)?;
                    l248 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l247, 4u32)?;
                    l249 = s_i32_0;
                    l250 = 0i32;
                    'blk_74: {
                        'blk_75: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l250, l249) != 0 {
                                break 'blk_74;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l248, ops::i32_mul(l250, 4i32)), 0u32)?;
                            l251 = s_i32_0;
                            'blk_76: {
                                'blk_77: {
                                    if ops::i32_eqz(l2) != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l251, 8u32)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_78: {
                                    if s_i32_0 != 0 {
                                        break 'blk_76;
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 24i64, host)?;
                                l252 = s_i32_0;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                                l253 = s_i32_1;
                                ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                                ops::i32_store(vm, 0, l253, 4u32, 10i32)?;
                                ops::i32_store(vm, 0, l253, 8u32, 10i32)?;
                                ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l253, 16u32, 7232614358460819236i64)?;
                                ops::i32_store8(vm, 0, l253, 24u32, 99i32)?;
                                ops::i32_store8(vm, 0, l253, 25u32, 95i32)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l252, l253, host)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l232, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l252, s_i32_1, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l252, host)?;
                                l254 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l251, 8u32)?;
                                l255 = s_i32_0;
                                l256 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l251, 9u32)?;
                                l257 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l251, 10u32)?;
                                l258 = s_i32_0;
                                l259 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l251, 9u32)?;
                                l260 = s_i32_0;
                                l261 = l219;
                                l262 = l254;
                                l263 = l254;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l264 = s_i32_0;
                                ops::i32_store(vm, 0, l264, 0u32, ops::i32_add(l264, 16i32))?;
                                ops::i32_store(vm, 0, l264, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l264, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l264, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l264, 16u32, l263)?;
                                l265 = l264;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 12u32)?;
                                l266 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 16u32)?;
                                l267 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 20u32)?;
                                l268 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 24u32)?;
                                l269 = s_i32_0;
                                l270 = l251;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l271 = s_i32_0;
                                ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                ops::i32_store(vm, 0, l271, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l271, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l271, 16u32, l270)?;
                                l272 = l271;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l273 = s_i32_0;
                                ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                                ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                                l274 = l273;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                l275 = s_i32_0;
                                ops::i32_store8(vm, 0, l275, 0u32, l255)?;
                                ops::i32_store8(vm, 0, l275, 1u32, l256)?;
                                ops::i32_store8(vm, 0, l275, 2u32, l257)?;
                                ops::i32_store8(vm, 0, l275, 3u32, l258)?;
                                ops::i32_store8(vm, 0, l275, 4u32, l259)?;
                                ops::i32_store8(vm, 0, l275, 5u32, l260)?;
                                ops::i32_store(vm, 0, l275, 8u32, l261)?;
                                ops::i32_store(vm, 0, l275, 12u32, l262)?;
                                ops::i32_store(vm, 0, l275, 16u32, l265)?;
                                ops::i32_store(vm, 0, l275, 20u32, l266)?;
                                ops::i32_store(vm, 0, l275, 24u32, l267)?;
                                ops::i32_store(vm, 0, l275, 28u32, l268)?;
                                ops::i32_store(vm, 0, l275, 32u32, l269)?;
                                ops::i32_store(vm, 0, l275, 36u32, l272)?;
                                ops::i32_store(vm, 0, l275, 40u32, l274)?;
                                l276 = l275;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l276, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l251, 20u32)?;
                                l277 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l277, 0u32)?;
                                l278 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l277, 4u32)?;
                                l279 = s_i32_0;
                                l280 = 0i32;
                                'blk_79: {
                                    'blk_80: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l280, l279) != 0 {
                                            break 'blk_79;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l278, ops::i32_mul(l280, 4i32)), 0u32)?;
                                        l281 = s_i32_0;
                                        'blk_81: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l281, host)?;
                                            l282 = s_i64_0;
                                            l283 = l282;
                                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                            'blk_82: {
                                                if ops::i64_lt_u(l283, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l284 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l283, host)?;
                                                    l285 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l286 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l286, 0u32, l284)?;
                                                    ops::i32_store(vm, 0, l286, 4u32, l285)?;
                                                    s_i32_0 = l286;
                                                } else {
                                                    l287 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l288 = s_i32_0;
                                                    ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
                                                    ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
                                                    l289 = l288;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l290 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l290, 0u32, l287)?;
                                                    ops::i32_store(vm, 0, l290, 4u32, l289)?;
                                                    s_i32_0 = l290;
                                                }
                                            }
                                            l291 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l291, 0u32)?;
                                            'blk_83: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l291, 4u32)?;
                                                    l292 = s_i32_0;
                                                    s_i32_0 = l292;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l293 = s_i32_0;
                                                    ops::i32_store(vm, 0, l293, 0u32, ops::i32_add(l293, 16i32))?;
                                                    ops::i32_store(vm, 0, l293, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l293, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l293, 12u32, 1i32)?;
                                                    s_i32_0 = l293;
                                                }
                                            }
                                            l294 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l294, l281, host)?;
                                            'blk_84: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l294, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l295 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l295, l294, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l295, l281, host)?;
                                                    l296 = l282;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l295, host)?;
                                                    l297 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                                    'blk_85: {
                                                        if ops::i64_lt_u(l296, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l296, l297, host)?;
                                                            l298 = 1i32;
                                                            l299 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l300 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l300, 0u32, l298)?;
                                                            ops::i32_store8(vm, 0, l300, 1u32, l299)?;
                                                            s_i32_0 = l300;
                                                        } else {
                                                            l301 = 0i32;
                                                            l302 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l303 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l303, 0u32, l301)?;
                                                            ops::i32_store8(vm, 0, l303, 1u32, l302)?;
                                                            s_i32_0 = l303;
                                                        }
                                                    }
                                                    l304 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l304, 0u32)?;
                                                    'blk_86: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l304, 1u32)?;
                                                            l305 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l280 = ops::i32_add(l280, 1i32);
                                        continue 'blk_80;
                                        break 'blk_80;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l251, 12u32)?;
                                l306 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l306, 0u32)?;
                                l307 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l306, 4u32)?;
                                l308 = s_i32_0;
                                l309 = 0i32;
                                'blk_87: {
                                    'blk_88: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l309, l308) != 0 {
                                            break 'blk_87;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l307, ops::i32_mul(l309, 4i32)), 0u32)?;
                                        l310 = s_i32_0;
                                        'blk_89: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l310, host)?;
                                            'blk_90: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l310, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l310, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l309 = ops::i32_add(l309, 1i32);
                                        continue 'blk_88;
                                        break 'blk_88;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l251, 24u32)?;
                                l311 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l311, 0u32)?;
                                l312 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l311, 4u32)?;
                                l313 = s_i32_0;
                                l314 = 0i32;
                                'blk_91: {
                                    'blk_92: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l314, l313) != 0 {
                                            break 'blk_91;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l312, ops::i32_mul(l314, 4i32)), 0u32)?;
                                        l315 = s_i32_0;
                                        'blk_93: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l315, host)?;
                                            l316 = s_i64_0;
                                            l317 = l316;
                                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            'blk_94: {
                                                if ops::i64_lt_u(l317, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l318 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l317, host)?;
                                                    l319 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l320 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l320, 0u32, l318)?;
                                                    ops::i32_store(vm, 0, l320, 4u32, l319)?;
                                                    s_i32_0 = l320;
                                                } else {
                                                    l321 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l322 = s_i32_0;
                                                    ops::i32_store(vm, 0, l322, 0u32, ops::i32_add(l322, 16i32))?;
                                                    ops::i32_store(vm, 0, l322, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l322, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l322, 12u32, 1i32)?;
                                                    l323 = l322;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l324 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l324, 0u32, l321)?;
                                                    ops::i32_store(vm, 0, l324, 4u32, l323)?;
                                                    s_i32_0 = l324;
                                                }
                                            }
                                            l325 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l325, 0u32)?;
                                            'blk_95: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l325, 4u32)?;
                                                    l326 = s_i32_0;
                                                    s_i32_0 = l326;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l327 = s_i32_0;
                                                    ops::i32_store(vm, 0, l327, 0u32, ops::i32_add(l327, 16i32))?;
                                                    ops::i32_store(vm, 0, l327, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l327, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l327, 12u32, 1i32)?;
                                                    s_i32_0 = l327;
                                                }
                                            }
                                            l328 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l328, l315, host)?;
                                            'blk_96: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l328, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l329 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l329, l328, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l329, l315, host)?;
                                                    l330 = l316;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l329, host)?;
                                                    l331 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                                    'blk_97: {
                                                        if ops::i64_lt_u(l330, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l330, l331, host)?;
                                                            l332 = 1i32;
                                                            l333 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l334 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l334, 0u32, l332)?;
                                                            ops::i32_store8(vm, 0, l334, 1u32, l333)?;
                                                            s_i32_0 = l334;
                                                        } else {
                                                            l335 = 0i32;
                                                            l336 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l337 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l337, 0u32, l335)?;
                                                            ops::i32_store8(vm, 0, l337, 1u32, l336)?;
                                                            s_i32_0 = l337;
                                                        }
                                                    }
                                                    l338 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l338, 0u32)?;
                                                    'blk_98: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l338, 1u32)?;
                                                            l339 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l315, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l314 = ops::i32_add(l314, 1i32);
                                        continue 'blk_92;
                                        break 'blk_92;
                                    }
                                }
                            }
                            l250 = ops::i32_add(l250, 1i32);
                            continue 'blk_75;
                            break 'blk_75;
                        }
                    }
                } else {
                }
            }
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
    l340 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l340, 4u32)?;
    l341 = ops::i64_extend_i32_u(s_i32_0);
    'blk_99: {
        if ops::i64_eq(l341, 0i64) != 0 {
            l342 = l10;
            l343 = 1i32;
            l344 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l345 = s_i32_0;
            ops::i32_store(vm, 0, l345, 0u32, l342)?;
            ops::i32_store8(vm, 0, l345, 4u32, l343)?;
            ops::i32_store(vm, 0, l345, 8u32, l344)?;
            l346 = l345;
            return Ok(l346);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l340, host)?;
    l347 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l341, host)?;
    l348 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 28usize, l341, host)?;
    l349 = s_i32_0;
    l350 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
    l351 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l350, 4u32)?;
    l352 = s_i32_0;
    l353 = 0i32;
    'blk_100: {
        'blk_101: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l353, l352) != 0 {
                break 'blk_100;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l351, ops::i32_mul(l353, 4i32)), 0u32)?;
            l354 = s_i32_0;
            'blk_102: {
                s_i32_0 = ops::i32_load(vm, 0, l354, 32u32)?;
                l355 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l355, 0u32)?;
                l356 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l355, 4u32)?;
                l357 = s_i32_0;
                l358 = 0i32;
                'blk_103: {
                    'blk_104: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l358, l357) != 0 {
                            break 'blk_103;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l356, ops::i32_mul(l358, 4i32)), 0u32)?;
                        l359 = s_i32_0;
                        'blk_105: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, l115, l359, host)?;
                            'blk_106: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l360 = 0i64;
                                    'blk_107: {
                                        'blk_108: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l360, l341)) != 0 {
                                                break 'blk_107;
                                            }
                                            l361 = l340;
                                            l362 = l360;
                                            s_i32_1 = ops::i32_load(vm, 0, l361, 4u32)?;
                                            'blk_109: {
                                                if ops::i64_lt_u(l362, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l363 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l361, l362, host)?;
                                                    l364 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l365 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l365, 0u32, l363)?;
                                                    ops::i32_store(vm, 0, l365, 4u32, l364)?;
                                                    s_i32_0 = l365;
                                                } else {
                                                    l366 = 0i32;
                                                    l367 = 0i32;
                                                    l368 = 0i32;
                                                    l369 = 0i32;
                                                    l370 = 0i32;
                                                    l371 = 0i32;
                                                    l372 = 0i32;
                                                    l373 = 0i64;
                                                    l374 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l375 = s_i32_0;
                                                    ops::i64_store(vm, 0, l375, 0u32, l373)?;
                                                    ops::i64_store(vm, 0, l375, 8u32, l374)?;
                                                    l376 = l375;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l377 = s_i32_0;
                                                    ops::i32_store(vm, 0, l377, 0u32, ops::i32_add(l377, 16i32))?;
                                                    ops::i32_store(vm, 0, l377, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l377, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l377, 12u32, 1i32)?;
                                                    l378 = l377;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l379 = s_i32_0;
                                                    ops::i32_store(vm, 0, l379, 0u32, ops::i32_add(l379, 16i32))?;
                                                    ops::i32_store(vm, 0, l379, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l379, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l379, 12u32, 1i32)?;
                                                    l380 = l379;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l381 = s_i32_0;
                                                    ops::i32_store(vm, 0, l381, 0u32, ops::i32_add(l381, 16i32))?;
                                                    ops::i32_store(vm, 0, l381, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l381, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l381, 12u32, 1i32)?;
                                                    l382 = l381;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l383 = s_i32_0;
                                                    ops::i32_store(vm, 0, l383, 0u32, ops::i32_add(l383, 16i32))?;
                                                    ops::i32_store(vm, 0, l383, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l383, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l383, 12u32, 1i32)?;
                                                    l384 = l383;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l385 = s_i32_0;
                                                    ops::i32_store(vm, 0, l385, 0u32, ops::i32_add(l385, 16i32))?;
                                                    ops::i32_store(vm, 0, l385, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l385, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l385, 12u32, 1i32)?;
                                                    l386 = l385;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l387 = s_i32_0;
                                                    ops::i32_store(vm, 0, l387, 0u32, ops::i32_add(l387, 16i32))?;
                                                    ops::i32_store(vm, 0, l387, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l387, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l387, 12u32, 1i32)?;
                                                    l388 = l387;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l389 = s_i32_0;
                                                    ops::i32_store(vm, 0, l389, 0u32, ops::i32_add(l389, 16i32))?;
                                                    ops::i32_store(vm, 0, l389, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l389, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l389, 12u32, 1i32)?;
                                                    l390 = l389;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l391 = s_i32_0;
                                                    ops::i32_store(vm, 0, l391, 0u32, ops::i32_add(l391, 16i32))?;
                                                    ops::i32_store(vm, 0, l391, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l391, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l391, 12u32, 1i32)?;
                                                    l392 = l391;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                    l393 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l393, 0u32, l367)?;
                                                    ops::i32_store8(vm, 0, l393, 1u32, l368)?;
                                                    ops::i32_store8(vm, 0, l393, 2u32, l369)?;
                                                    ops::i32_store8(vm, 0, l393, 3u32, l370)?;
                                                    ops::i32_store8(vm, 0, l393, 4u32, l371)?;
                                                    ops::i32_store8(vm, 0, l393, 5u32, l372)?;
                                                    ops::i32_store(vm, 0, l393, 8u32, l376)?;
                                                    ops::i32_store(vm, 0, l393, 12u32, l378)?;
                                                    ops::i32_store(vm, 0, l393, 16u32, l380)?;
                                                    ops::i32_store(vm, 0, l393, 20u32, l382)?;
                                                    ops::i32_store(vm, 0, l393, 24u32, l384)?;
                                                    ops::i32_store(vm, 0, l393, 28u32, l386)?;
                                                    ops::i32_store(vm, 0, l393, 32u32, l388)?;
                                                    ops::i32_store(vm, 0, l393, 36u32, l390)?;
                                                    ops::i32_store(vm, 0, l393, 40u32, l392)?;
                                                    l394 = l393;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l395 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l395, 0u32, l366)?;
                                                    ops::i32_store(vm, 0, l395, 4u32, l394)?;
                                                    s_i32_0 = l395;
                                                }
                                            }
                                            vm.deduct_1(host)?;
                                            l396 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l396, 0u32)?;
                                            'blk_110: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l396, 4u32)?;
                                                    l397 = s_i32_0;
                                                    s_i32_0 = l397;
                                                } else {
                                                    break 'blk_107;
                                                }
                                            }
                                            l398 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l398, 5u32)?;
                                            'blk_111: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l398, l359, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_112: {
                                                if s_i32_0 != 0 {
                                                    l399 = l360;
                                                    s_i32_1 = ops::i32_load(vm, 0, l348, 4u32)?;
                                                    'blk_113: {
                                                        if ops::i64_lt_u(l399, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l400 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l348, l399, host)?;
                                                            l401 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l402 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l402, 0u32, l400)?;
                                                            ops::i32_store8(vm, 0, l402, 1u32, l401)?;
                                                            s_i32_0 = l402;
                                                        } else {
                                                            l403 = 0i32;
                                                            l404 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l405 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l405, 0u32, l403)?;
                                                            ops::i32_store8(vm, 0, l405, 1u32, l404)?;
                                                            s_i32_0 = l405;
                                                        }
                                                    }
                                                    l406 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l406, 0u32)?;
                                                    'blk_114: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l406, 1u32)?;
                                                            l407 = s_i32_0;
                                                            s_i32_0 = l407;
                                                        } else {
                                                            s_i32_0 = 1i32;
                                                        }
                                                    }
                                                    l408 = s_i32_0;
                                                    'blk_115: {
                                                        if ops::i32_eqz(l408) != 0 {
                                                            l409 = l360;
                                                            l410 = 1i32;
                                                            s_i32_1 = ops::i32_load(vm, 0, l348, 4u32)?;
                                                            'blk_116: {
                                                                if ops::i64_lt_u(l409, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l348, l409, l410, host)?;
                                                                    l411 = 1i32;
                                                                    l412 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l413 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l413, 0u32, l411)?;
                                                                    ops::i32_store8(vm, 0, l413, 1u32, l412)?;
                                                                    s_i32_0 = l413;
                                                                } else {
                                                                    l414 = 0i32;
                                                                    l415 = 2i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l416 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l416, 0u32, l414)?;
                                                                    ops::i32_store8(vm, 0, l416, 1u32, l415)?;
                                                                    s_i32_0 = l416;
                                                                }
                                                            }
                                                            l417 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l417, 0u32)?;
                                                            'blk_117: {
                                                                if s_i32_0 != 0 {
                                                                } else {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l417, 1u32)?;
                                                                    l418 = s_i32_0;
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l349, l360, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l360 = ops::i64_add(l360, 1i64);
                                            continue 'blk_108;
                                            break 'blk_108;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l358 = ops::i32_add(l358, 1i32);
                        continue 'blk_104;
                        break 'blk_104;
                    }
                }
            }
            l353 = ops::i32_add(l353, 1i32);
            continue 'blk_101;
            break 'blk_101;
        }
    }
    l419 = 0i64;
    'blk_118: {
        'blk_119: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l349, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l419, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_118;
            }
            l420 = l419;
            s_i32_1 = ops::i32_load(vm, 0, l349, 4u32)?;
            'blk_120: {
                if ops::i64_lt_u(l420, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l421 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l349, l420, host)?;
                    l422 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l423 = s_i32_0;
                    ops::i32_store8(vm, 0, l423, 0u32, l421)?;
                    ops::i64_store(vm, 0, l423, 8u32, l422)?;
                    s_i32_0 = l423;
                } else {
                    l424 = 0i32;
                    l425 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l426 = s_i32_0;
                    ops::i32_store8(vm, 0, l426, 0u32, l424)?;
                    ops::i64_store(vm, 0, l426, 8u32, l425)?;
                    s_i32_0 = l426;
                }
            }
            l427 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l427, 0u32)?;
            'blk_121: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l427, 8u32)?;
                    l428 = s_i64_0;
                    s_i64_0 = l428;
                } else {
                    break 'blk_118;
                }
            }
            l429 = s_i64_0;
            l419 = ops::i64_add(l419, 1i64);
            l430 = l347;
            l431 = l429;
            s_i32_1 = ops::i32_load(vm, 0, l430, 4u32)?;
            'blk_122: {
                if ops::i64_lt_u(l431, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l432 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l430, l431, host)?;
                    l433 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l434 = s_i32_0;
                    ops::i32_store8(vm, 0, l434, 0u32, l432)?;
                    ops::i32_store(vm, 0, l434, 4u32, l433)?;
                    s_i32_0 = l434;
                } else {
                    l435 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l436 = s_i32_0;
                    ops::i32_store(vm, 0, l436, 0u32, ops::i32_add(l436, 16i32))?;
                    ops::i32_store(vm, 0, l436, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l436, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l436, 12u32, 1i32)?;
                    l437 = l436;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l438 = s_i32_0;
                    ops::i32_store8(vm, 0, l438, 0u32, l435)?;
                    ops::i32_store(vm, 0, l438, 4u32, l437)?;
                    s_i32_0 = l438;
                }
            }
            l439 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l439, 0u32)?;
            'blk_123: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l439, 4u32)?;
                    l440 = s_i32_0;
                    l441 = l440;
                    s_i32_0 = ops::i32_load(vm, 0, l441, 0u32)?;
                    l442 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l441, 4u32)?;
                    l443 = s_i32_0;
                    l444 = 0i32;
                    'blk_124: {
                        'blk_125: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l444, l443) != 0 {
                                break 'blk_124;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l442, ops::i32_mul(l444, 8i32)), 0u32)?;
                            l445 = s_i64_0;
                            'blk_126: {
                                l446 = l340;
                                l447 = l445;
                                s_i32_1 = ops::i32_load(vm, 0, l446, 4u32)?;
                                'blk_127: {
                                    if ops::i64_lt_u(l447, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l448 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l446, l447, host)?;
                                        l449 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l450 = s_i32_0;
                                        ops::i32_store8(vm, 0, l450, 0u32, l448)?;
                                        ops::i32_store(vm, 0, l450, 4u32, l449)?;
                                        s_i32_0 = l450;
                                    } else {
                                        l451 = 0i32;
                                        l452 = 0i32;
                                        l453 = 0i32;
                                        l454 = 0i32;
                                        l455 = 0i32;
                                        l456 = 0i32;
                                        l457 = 0i32;
                                        l458 = 0i64;
                                        l459 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l460 = s_i32_0;
                                        ops::i64_store(vm, 0, l460, 0u32, l458)?;
                                        ops::i64_store(vm, 0, l460, 8u32, l459)?;
                                        l461 = l460;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l462 = s_i32_0;
                                        ops::i32_store(vm, 0, l462, 0u32, ops::i32_add(l462, 16i32))?;
                                        ops::i32_store(vm, 0, l462, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l462, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l462, 12u32, 1i32)?;
                                        l463 = l462;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l464 = s_i32_0;
                                        ops::i32_store(vm, 0, l464, 0u32, ops::i32_add(l464, 16i32))?;
                                        ops::i32_store(vm, 0, l464, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l464, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l464, 12u32, 1i32)?;
                                        l465 = l464;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l466 = s_i32_0;
                                        ops::i32_store(vm, 0, l466, 0u32, ops::i32_add(l466, 16i32))?;
                                        ops::i32_store(vm, 0, l466, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l466, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l466, 12u32, 1i32)?;
                                        l467 = l466;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l468 = s_i32_0;
                                        ops::i32_store(vm, 0, l468, 0u32, ops::i32_add(l468, 16i32))?;
                                        ops::i32_store(vm, 0, l468, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l468, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l468, 12u32, 1i32)?;
                                        l469 = l468;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l470 = s_i32_0;
                                        ops::i32_store(vm, 0, l470, 0u32, ops::i32_add(l470, 16i32))?;
                                        ops::i32_store(vm, 0, l470, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l470, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l470, 12u32, 1i32)?;
                                        l471 = l470;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l472 = s_i32_0;
                                        ops::i32_store(vm, 0, l472, 0u32, ops::i32_add(l472, 16i32))?;
                                        ops::i32_store(vm, 0, l472, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l472, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l472, 12u32, 1i32)?;
                                        l473 = l472;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l474 = s_i32_0;
                                        ops::i32_store(vm, 0, l474, 0u32, ops::i32_add(l474, 16i32))?;
                                        ops::i32_store(vm, 0, l474, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l474, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l474, 12u32, 1i32)?;
                                        l475 = l474;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l476 = s_i32_0;
                                        ops::i32_store(vm, 0, l476, 0u32, ops::i32_add(l476, 16i32))?;
                                        ops::i32_store(vm, 0, l476, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l476, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l476, 12u32, 1i32)?;
                                        l477 = l476;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                        l478 = s_i32_0;
                                        ops::i32_store8(vm, 0, l478, 0u32, l452)?;
                                        ops::i32_store8(vm, 0, l478, 1u32, l453)?;
                                        ops::i32_store8(vm, 0, l478, 2u32, l454)?;
                                        ops::i32_store8(vm, 0, l478, 3u32, l455)?;
                                        ops::i32_store8(vm, 0, l478, 4u32, l456)?;
                                        ops::i32_store8(vm, 0, l478, 5u32, l457)?;
                                        ops::i32_store(vm, 0, l478, 8u32, l461)?;
                                        ops::i32_store(vm, 0, l478, 12u32, l463)?;
                                        ops::i32_store(vm, 0, l478, 16u32, l465)?;
                                        ops::i32_store(vm, 0, l478, 20u32, l467)?;
                                        ops::i32_store(vm, 0, l478, 24u32, l469)?;
                                        ops::i32_store(vm, 0, l478, 28u32, l471)?;
                                        ops::i32_store(vm, 0, l478, 32u32, l473)?;
                                        ops::i32_store(vm, 0, l478, 36u32, l475)?;
                                        ops::i32_store(vm, 0, l478, 40u32, l477)?;
                                        l479 = l478;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l480 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l480, 0u32, l451)?;
                                        ops::i32_store(vm, 0, l480, 4u32, l479)?;
                                        s_i32_0 = l480;
                                    }
                                }
                                l481 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l481, 0u32)?;
                                'blk_128: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l481, 4u32)?;
                                        l482 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l482, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l483 = s_i32_0;
                                l484 = l445;
                                s_i32_1 = ops::i32_load(vm, 0, l348, 4u32)?;
                                'blk_129: {
                                    if ops::i64_lt_u(l484, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l485 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l348, l484, host)?;
                                        l486 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l487 = s_i32_0;
                                        ops::i32_store8(vm, 0, l487, 0u32, l485)?;
                                        ops::i32_store8(vm, 0, l487, 1u32, l486)?;
                                        s_i32_0 = l487;
                                    } else {
                                        l488 = 0i32;
                                        l489 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l490 = s_i32_0;
                                        ops::i32_store8(vm, 0, l490, 0u32, l488)?;
                                        ops::i32_store8(vm, 0, l490, 1u32, l489)?;
                                        s_i32_0 = l490;
                                    }
                                }
                                l491 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l491, 0u32)?;
                                'blk_130: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l491, 1u32)?;
                                        l492 = s_i32_0;
                                        s_i32_0 = l492;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l493 = s_i32_0;
                                'blk_131: {
                                    if ops::i32_eqz(l483) != 0 {
                                        s_i32_0 = ops::i32_eqz(l493);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_132: {
                                    if s_i32_0 != 0 {
                                        l494 = l445;
                                        l495 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l348, 4u32)?;
                                        'blk_133: {
                                            if ops::i64_lt_u(l494, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l348, l494, l495, host)?;
                                                l496 = 1i32;
                                                l497 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l498 = s_i32_0;
                                                ops::i32_store8(vm, 0, l498, 0u32, l496)?;
                                                ops::i32_store8(vm, 0, l498, 1u32, l497)?;
                                                s_i32_0 = l498;
                                            } else {
                                                l499 = 0i32;
                                                l500 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l501 = s_i32_0;
                                                ops::i32_store8(vm, 0, l501, 0u32, l499)?;
                                                ops::i32_store8(vm, 0, l501, 1u32, l500)?;
                                                s_i32_0 = l501;
                                            }
                                        }
                                        l502 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l502, 0u32)?;
                                        'blk_134: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l502, 1u32)?;
                                                l503 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l349, l445, host)?;
                                    } else {
                                    }
                                }
                            }
                            l444 = ops::i32_add(l444, 1i32);
                            continue 'blk_125;
                            break 'blk_125;
                        }
                    }
                } else {
                }
            }
            continue 'blk_119;
            break 'blk_119;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 36usize, 0i64, l341, host)?;
    l504 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 36usize, -1i64, l341, host)?;
    l505 = s_i32_0;
    l506 = 0i64;
    'blk_135: {
        'blk_136: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l506, l341)) != 0 {
                break 'blk_135;
            }
            l507 = l340;
            l508 = l506;
            s_i32_1 = ops::i32_load(vm, 0, l507, 4u32)?;
            'blk_137: {
                if ops::i64_lt_u(l508, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l509 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l507, l508, host)?;
                    l510 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l511 = s_i32_0;
                    ops::i32_store8(vm, 0, l511, 0u32, l509)?;
                    ops::i32_store(vm, 0, l511, 4u32, l510)?;
                    s_i32_0 = l511;
                } else {
                    l512 = 0i32;
                    l513 = 0i32;
                    l514 = 0i32;
                    l515 = 0i32;
                    l516 = 0i32;
                    l517 = 0i32;
                    l518 = 0i32;
                    l519 = 0i64;
                    l520 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l521 = s_i32_0;
                    ops::i64_store(vm, 0, l521, 0u32, l519)?;
                    ops::i64_store(vm, 0, l521, 8u32, l520)?;
                    l522 = l521;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l523 = s_i32_0;
                    ops::i32_store(vm, 0, l523, 0u32, ops::i32_add(l523, 16i32))?;
                    ops::i32_store(vm, 0, l523, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l523, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l523, 12u32, 1i32)?;
                    l524 = l523;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l525 = s_i32_0;
                    ops::i32_store(vm, 0, l525, 0u32, ops::i32_add(l525, 16i32))?;
                    ops::i32_store(vm, 0, l525, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l525, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l525, 12u32, 1i32)?;
                    l526 = l525;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l527 = s_i32_0;
                    ops::i32_store(vm, 0, l527, 0u32, ops::i32_add(l527, 16i32))?;
                    ops::i32_store(vm, 0, l527, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l527, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l527, 12u32, 1i32)?;
                    l528 = l527;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l529 = s_i32_0;
                    ops::i32_store(vm, 0, l529, 0u32, ops::i32_add(l529, 16i32))?;
                    ops::i32_store(vm, 0, l529, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l529, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l529, 12u32, 1i32)?;
                    l530 = l529;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l531 = s_i32_0;
                    ops::i32_store(vm, 0, l531, 0u32, ops::i32_add(l531, 16i32))?;
                    ops::i32_store(vm, 0, l531, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l531, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l531, 12u32, 1i32)?;
                    l532 = l531;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l533 = s_i32_0;
                    ops::i32_store(vm, 0, l533, 0u32, ops::i32_add(l533, 16i32))?;
                    ops::i32_store(vm, 0, l533, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l533, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l533, 12u32, 1i32)?;
                    l534 = l533;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l535 = s_i32_0;
                    ops::i32_store(vm, 0, l535, 0u32, ops::i32_add(l535, 16i32))?;
                    ops::i32_store(vm, 0, l535, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l535, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l535, 12u32, 1i32)?;
                    l536 = l535;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l537 = s_i32_0;
                    ops::i32_store(vm, 0, l537, 0u32, ops::i32_add(l537, 16i32))?;
                    ops::i32_store(vm, 0, l537, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l537, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l537, 12u32, 1i32)?;
                    l538 = l537;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l539 = s_i32_0;
                    ops::i32_store8(vm, 0, l539, 0u32, l513)?;
                    ops::i32_store8(vm, 0, l539, 1u32, l514)?;
                    ops::i32_store8(vm, 0, l539, 2u32, l515)?;
                    ops::i32_store8(vm, 0, l539, 3u32, l516)?;
                    ops::i32_store8(vm, 0, l539, 4u32, l517)?;
                    ops::i32_store8(vm, 0, l539, 5u32, l518)?;
                    ops::i32_store(vm, 0, l539, 8u32, l522)?;
                    ops::i32_store(vm, 0, l539, 12u32, l524)?;
                    ops::i32_store(vm, 0, l539, 16u32, l526)?;
                    ops::i32_store(vm, 0, l539, 20u32, l528)?;
                    ops::i32_store(vm, 0, l539, 24u32, l530)?;
                    ops::i32_store(vm, 0, l539, 28u32, l532)?;
                    ops::i32_store(vm, 0, l539, 32u32, l534)?;
                    ops::i32_store(vm, 0, l539, 36u32, l536)?;
                    ops::i32_store(vm, 0, l539, 40u32, l538)?;
                    l540 = l539;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l541 = s_i32_0;
                    ops::i32_store8(vm, 0, l541, 0u32, l512)?;
                    ops::i32_store(vm, 0, l541, 4u32, l540)?;
                    s_i32_0 = l541;
                }
            }
            vm.deduct_1(host)?;
            l542 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l542, 0u32)?;
            'blk_138: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l542, 4u32)?;
                    l543 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l543, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l544 = s_i32_0;
            'blk_139: {
                if l544 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l341, host)?;
                    l545 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 28usize, 8i64, host)?;
                    l546 = s_i32_0;
                    l547 = l347;
                    l548 = l506;
                    s_i32_1 = ops::i32_load(vm, 0, l547, 4u32)?;
                    'blk_140: {
                        if ops::i64_lt_u(l548, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l549 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l547, l548, host)?;
                            l550 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l551 = s_i32_0;
                            ops::i32_store8(vm, 0, l551, 0u32, l549)?;
                            ops::i32_store(vm, 0, l551, 4u32, l550)?;
                            s_i32_0 = l551;
                        } else {
                            l552 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l553 = s_i32_0;
                            ops::i32_store(vm, 0, l553, 0u32, ops::i32_add(l553, 16i32))?;
                            ops::i32_store(vm, 0, l553, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l553, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l553, 12u32, 1i32)?;
                            l554 = l553;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l555 = s_i32_0;
                            ops::i32_store8(vm, 0, l555, 0u32, l552)?;
                            ops::i32_store(vm, 0, l555, 4u32, l554)?;
                            s_i32_0 = l555;
                        }
                    }
                    l556 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l556, 0u32)?;
                    'blk_141: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l556, 4u32)?;
                            l557 = s_i32_0;
                            l558 = l557;
                            s_i32_0 = ops::i32_load(vm, 0, l558, 0u32)?;
                            l559 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l558, 4u32)?;
                            l560 = s_i32_0;
                            l561 = 0i32;
                            'blk_142: {
                                'blk_143: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l561, l560) != 0 {
                                        break 'blk_142;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l559, ops::i32_mul(l561, 8i32)), 0u32)?;
                                    l562 = s_i64_0;
                                    'blk_144: {
                                        l563 = l340;
                                        l564 = l562;
                                        s_i32_1 = ops::i32_load(vm, 0, l563, 4u32)?;
                                        'blk_145: {
                                            if ops::i64_lt_u(l564, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l565 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l563, l564, host)?;
                                                l566 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l567 = s_i32_0;
                                                ops::i32_store8(vm, 0, l567, 0u32, l565)?;
                                                ops::i32_store(vm, 0, l567, 4u32, l566)?;
                                                s_i32_0 = l567;
                                            } else {
                                                l568 = 0i32;
                                                l569 = 0i32;
                                                l570 = 0i32;
                                                l571 = 0i32;
                                                l572 = 0i32;
                                                l573 = 0i32;
                                                l574 = 0i32;
                                                l575 = 0i64;
                                                l576 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l577 = s_i32_0;
                                                ops::i64_store(vm, 0, l577, 0u32, l575)?;
                                                ops::i64_store(vm, 0, l577, 8u32, l576)?;
                                                l578 = l577;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l579 = s_i32_0;
                                                ops::i32_store(vm, 0, l579, 0u32, ops::i32_add(l579, 16i32))?;
                                                ops::i32_store(vm, 0, l579, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l579, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l579, 12u32, 1i32)?;
                                                l580 = l579;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l581 = s_i32_0;
                                                ops::i32_store(vm, 0, l581, 0u32, ops::i32_add(l581, 16i32))?;
                                                ops::i32_store(vm, 0, l581, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l581, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l581, 12u32, 1i32)?;
                                                l582 = l581;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l583 = s_i32_0;
                                                ops::i32_store(vm, 0, l583, 0u32, ops::i32_add(l583, 16i32))?;
                                                ops::i32_store(vm, 0, l583, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l583, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l583, 12u32, 1i32)?;
                                                l584 = l583;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l585 = s_i32_0;
                                                ops::i32_store(vm, 0, l585, 0u32, ops::i32_add(l585, 16i32))?;
                                                ops::i32_store(vm, 0, l585, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l585, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l585, 12u32, 1i32)?;
                                                l586 = l585;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l587 = s_i32_0;
                                                ops::i32_store(vm, 0, l587, 0u32, ops::i32_add(l587, 16i32))?;
                                                ops::i32_store(vm, 0, l587, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l587, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l587, 12u32, 1i32)?;
                                                l588 = l587;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l589 = s_i32_0;
                                                ops::i32_store(vm, 0, l589, 0u32, ops::i32_add(l589, 16i32))?;
                                                ops::i32_store(vm, 0, l589, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l589, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l589, 12u32, 1i32)?;
                                                l590 = l589;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l591 = s_i32_0;
                                                ops::i32_store(vm, 0, l591, 0u32, ops::i32_add(l591, 16i32))?;
                                                ops::i32_store(vm, 0, l591, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l591, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l591, 12u32, 1i32)?;
                                                l592 = l591;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l593 = s_i32_0;
                                                ops::i32_store(vm, 0, l593, 0u32, ops::i32_add(l593, 16i32))?;
                                                ops::i32_store(vm, 0, l593, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l593, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l593, 12u32, 1i32)?;
                                                l594 = l593;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l595 = s_i32_0;
                                                ops::i32_store8(vm, 0, l595, 0u32, l569)?;
                                                ops::i32_store8(vm, 0, l595, 1u32, l570)?;
                                                ops::i32_store8(vm, 0, l595, 2u32, l571)?;
                                                ops::i32_store8(vm, 0, l595, 3u32, l572)?;
                                                ops::i32_store8(vm, 0, l595, 4u32, l573)?;
                                                ops::i32_store8(vm, 0, l595, 5u32, l574)?;
                                                ops::i32_store(vm, 0, l595, 8u32, l578)?;
                                                ops::i32_store(vm, 0, l595, 12u32, l580)?;
                                                ops::i32_store(vm, 0, l595, 16u32, l582)?;
                                                ops::i32_store(vm, 0, l595, 20u32, l584)?;
                                                ops::i32_store(vm, 0, l595, 24u32, l586)?;
                                                ops::i32_store(vm, 0, l595, 28u32, l588)?;
                                                ops::i32_store(vm, 0, l595, 32u32, l590)?;
                                                ops::i32_store(vm, 0, l595, 36u32, l592)?;
                                                ops::i32_store(vm, 0, l595, 40u32, l594)?;
                                                l596 = l595;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l597 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l597, 0u32, l568)?;
                                                ops::i32_store(vm, 0, l597, 4u32, l596)?;
                                                s_i32_0 = l597;
                                            }
                                        }
                                        l598 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l598, 0u32)?;
                                        'blk_146: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l598, 4u32)?;
                                                l599 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l599, 5u32)?;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l600 = s_i32_0;
                                        l601 = l562;
                                        s_i32_1 = ops::i32_load(vm, 0, l545, 4u32)?;
                                        'blk_147: {
                                            if ops::i64_lt_u(l601, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l602 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l545, l601, host)?;
                                                l603 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l604 = s_i32_0;
                                                ops::i32_store8(vm, 0, l604, 0u32, l602)?;
                                                ops::i32_store8(vm, 0, l604, 1u32, l603)?;
                                                s_i32_0 = l604;
                                            } else {
                                                l605 = 0i32;
                                                l606 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l607 = s_i32_0;
                                                ops::i32_store8(vm, 0, l607, 0u32, l605)?;
                                                ops::i32_store8(vm, 0, l607, 1u32, l606)?;
                                                s_i32_0 = l607;
                                            }
                                        }
                                        l608 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l608, 0u32)?;
                                        'blk_148: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l608, 1u32)?;
                                                l609 = s_i32_0;
                                                s_i32_0 = l609;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l610 = s_i32_0;
                                        'blk_149: {
                                            if ops::i32_eqz(l600) != 0 {
                                                s_i32_0 = ops::i32_eqz(l610);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_150: {
                                            if s_i32_0 != 0 {
                                                l611 = l562;
                                                l612 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l545, 4u32)?;
                                                'blk_151: {
                                                    if ops::i64_lt_u(l611, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l545, l611, l612, host)?;
                                                        l613 = 1i32;
                                                        l614 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l615 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l615, 0u32, l613)?;
                                                        ops::i32_store8(vm, 0, l615, 1u32, l614)?;
                                                        s_i32_0 = l615;
                                                    } else {
                                                        l616 = 0i32;
                                                        l617 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l618 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l618, 0u32, l616)?;
                                                        ops::i32_store8(vm, 0, l618, 1u32, l617)?;
                                                        s_i32_0 = l618;
                                                    }
                                                }
                                                l619 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l619, 0u32)?;
                                                'blk_152: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l619, 1u32)?;
                                                        l620 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l546, l562, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l561 = ops::i32_add(l561, 1i32);
                                    continue 'blk_143;
                                    break 'blk_143;
                                }
                            }
                        } else {
                        }
                    }
                    l621 = 0i64;
                    'blk_153: {
                        'blk_154: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l546, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l621, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_153;
                            }
                            l622 = l621;
                            s_i32_1 = ops::i32_load(vm, 0, l546, 4u32)?;
                            'blk_155: {
                                if ops::i64_lt_u(l622, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l623 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l546, l622, host)?;
                                    l624 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l625 = s_i32_0;
                                    ops::i32_store8(vm, 0, l625, 0u32, l623)?;
                                    ops::i64_store(vm, 0, l625, 8u32, l624)?;
                                    s_i32_0 = l625;
                                } else {
                                    l626 = 0i32;
                                    l627 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l628 = s_i32_0;
                                    ops::i32_store8(vm, 0, l628, 0u32, l626)?;
                                    ops::i64_store(vm, 0, l628, 8u32, l627)?;
                                    s_i32_0 = l628;
                                }
                            }
                            l629 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l629, 0u32)?;
                            'blk_156: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l629, 8u32)?;
                                    l630 = s_i64_0;
                                    s_i64_0 = l630;
                                } else {
                                    break 'blk_153;
                                }
                            }
                            l631 = s_i64_0;
                            l621 = ops::i64_add(l621, 1i64);
                            l632 = l631;
                            s_i32_1 = ops::i32_load(vm, 0, l504, 4u32)?;
                            'blk_157: {
                                if ops::i64_lt_u(l632, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l633 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l504, l632, host)?;
                                    l634 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l635 = s_i32_0;
                                    ops::i32_store8(vm, 0, l635, 0u32, l633)?;
                                    ops::i64_store(vm, 0, l635, 8u32, l634)?;
                                    s_i32_0 = l635;
                                } else {
                                    l636 = 0i32;
                                    l637 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l638 = s_i32_0;
                                    ops::i32_store8(vm, 0, l638, 0u32, l636)?;
                                    ops::i64_store(vm, 0, l638, 8u32, l637)?;
                                    s_i32_0 = l638;
                                }
                            }
                            l639 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l639, 0u32)?;
                            'blk_158: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l639, 8u32)?;
                                    l640 = s_i64_0;
                                    s_i64_0 = l640;
                                } else {
                                    s_i64_0 = 0i64;
                                }
                            }
                            l641 = s_i64_0;
                            l642 = l631;
                            l643 = ops::i64_add(l641, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l504, 4u32)?;
                            'blk_159: {
                                if ops::i64_lt_u(l642, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 37usize, l504, l642, l643, host)?;
                                    l644 = 1i32;
                                    l645 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l646 = s_i32_0;
                                    ops::i32_store8(vm, 0, l646, 0u32, l644)?;
                                    ops::i32_store8(vm, 0, l646, 1u32, l645)?;
                                    s_i32_0 = l646;
                                } else {
                                    l647 = 0i32;
                                    l648 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l649 = s_i32_0;
                                    ops::i32_store8(vm, 0, l649, 0u32, l647)?;
                                    ops::i32_store8(vm, 0, l649, 1u32, l648)?;
                                    s_i32_0 = l649;
                                }
                            }
                            l650 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l650, 0u32)?;
                            'blk_160: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l650, 1u32)?;
                                    l651 = s_i32_0;
                                }
                            }
                            'blk_161: {
                                if ops::i64_eq(l641, 0i64) != 0 {
                                    l652 = l631;
                                    l653 = l506;
                                    s_i32_1 = ops::i32_load(vm, 0, l505, 4u32)?;
                                    'blk_162: {
                                        if ops::i64_lt_u(l652, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 37usize, l505, l652, l653, host)?;
                                            l654 = 1i32;
                                            l655 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l656 = s_i32_0;
                                            ops::i32_store8(vm, 0, l656, 0u32, l654)?;
                                            ops::i32_store8(vm, 0, l656, 1u32, l655)?;
                                            s_i32_0 = l656;
                                        } else {
                                            l657 = 0i32;
                                            l658 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l659 = s_i32_0;
                                            ops::i32_store8(vm, 0, l659, 0u32, l657)?;
                                            ops::i32_store8(vm, 0, l659, 1u32, l658)?;
                                            s_i32_0 = l659;
                                        }
                                    }
                                    l660 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l660, 0u32)?;
                                    'blk_163: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l660, 1u32)?;
                                            l661 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                            l662 = l347;
                            l663 = l631;
                            s_i32_1 = ops::i32_load(vm, 0, l662, 4u32)?;
                            'blk_164: {
                                if ops::i64_lt_u(l663, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l664 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l662, l663, host)?;
                                    l665 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l666 = s_i32_0;
                                    ops::i32_store8(vm, 0, l666, 0u32, l664)?;
                                    ops::i32_store(vm, 0, l666, 4u32, l665)?;
                                    s_i32_0 = l666;
                                } else {
                                    l667 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l668 = s_i32_0;
                                    ops::i32_store(vm, 0, l668, 0u32, ops::i32_add(l668, 16i32))?;
                                    ops::i32_store(vm, 0, l668, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l668, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l668, 12u32, 1i32)?;
                                    l669 = l668;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l670 = s_i32_0;
                                    ops::i32_store8(vm, 0, l670, 0u32, l667)?;
                                    ops::i32_store(vm, 0, l670, 4u32, l669)?;
                                    s_i32_0 = l670;
                                }
                            }
                            l671 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l671, 0u32)?;
                            'blk_165: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l671, 4u32)?;
                                    l672 = s_i32_0;
                                    l673 = l672;
                                    s_i32_0 = ops::i32_load(vm, 0, l673, 0u32)?;
                                    l674 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l673, 4u32)?;
                                    l675 = s_i32_0;
                                    l676 = 0i32;
                                    'blk_166: {
                                        'blk_167: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l676, l675) != 0 {
                                                break 'blk_166;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l674, ops::i32_mul(l676, 8i32)), 0u32)?;
                                            l677 = s_i64_0;
                                            'blk_168: {
                                                l678 = l340;
                                                l679 = l677;
                                                s_i32_1 = ops::i32_load(vm, 0, l678, 4u32)?;
                                                'blk_169: {
                                                    if ops::i64_lt_u(l679, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l680 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l678, l679, host)?;
                                                        l681 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l682 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l682, 0u32, l680)?;
                                                        ops::i32_store(vm, 0, l682, 4u32, l681)?;
                                                        s_i32_0 = l682;
                                                    } else {
                                                        l683 = 0i32;
                                                        l684 = 0i32;
                                                        l685 = 0i32;
                                                        l686 = 0i32;
                                                        l687 = 0i32;
                                                        l688 = 0i32;
                                                        l689 = 0i32;
                                                        l690 = 0i64;
                                                        l691 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l692 = s_i32_0;
                                                        ops::i64_store(vm, 0, l692, 0u32, l690)?;
                                                        ops::i64_store(vm, 0, l692, 8u32, l691)?;
                                                        l693 = l692;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l694 = s_i32_0;
                                                        ops::i32_store(vm, 0, l694, 0u32, ops::i32_add(l694, 16i32))?;
                                                        ops::i32_store(vm, 0, l694, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l694, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l694, 12u32, 1i32)?;
                                                        l695 = l694;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l696 = s_i32_0;
                                                        ops::i32_store(vm, 0, l696, 0u32, ops::i32_add(l696, 16i32))?;
                                                        ops::i32_store(vm, 0, l696, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l696, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l696, 12u32, 1i32)?;
                                                        l697 = l696;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l698 = s_i32_0;
                                                        ops::i32_store(vm, 0, l698, 0u32, ops::i32_add(l698, 16i32))?;
                                                        ops::i32_store(vm, 0, l698, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l698, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l698, 12u32, 1i32)?;
                                                        l699 = l698;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l700 = s_i32_0;
                                                        ops::i32_store(vm, 0, l700, 0u32, ops::i32_add(l700, 16i32))?;
                                                        ops::i32_store(vm, 0, l700, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l700, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l700, 12u32, 1i32)?;
                                                        l701 = l700;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l702 = s_i32_0;
                                                        ops::i32_store(vm, 0, l702, 0u32, ops::i32_add(l702, 16i32))?;
                                                        ops::i32_store(vm, 0, l702, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l702, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l702, 12u32, 1i32)?;
                                                        l703 = l702;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l704 = s_i32_0;
                                                        ops::i32_store(vm, 0, l704, 0u32, ops::i32_add(l704, 16i32))?;
                                                        ops::i32_store(vm, 0, l704, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l704, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l704, 12u32, 1i32)?;
                                                        l705 = l704;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l706 = s_i32_0;
                                                        ops::i32_store(vm, 0, l706, 0u32, ops::i32_add(l706, 16i32))?;
                                                        ops::i32_store(vm, 0, l706, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l706, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l706, 12u32, 1i32)?;
                                                        l707 = l706;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l708 = s_i32_0;
                                                        ops::i32_store(vm, 0, l708, 0u32, ops::i32_add(l708, 16i32))?;
                                                        ops::i32_store(vm, 0, l708, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l708, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l708, 12u32, 1i32)?;
                                                        l709 = l708;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l710 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l710, 0u32, l684)?;
                                                        ops::i32_store8(vm, 0, l710, 1u32, l685)?;
                                                        ops::i32_store8(vm, 0, l710, 2u32, l686)?;
                                                        ops::i32_store8(vm, 0, l710, 3u32, l687)?;
                                                        ops::i32_store8(vm, 0, l710, 4u32, l688)?;
                                                        ops::i32_store8(vm, 0, l710, 5u32, l689)?;
                                                        ops::i32_store(vm, 0, l710, 8u32, l693)?;
                                                        ops::i32_store(vm, 0, l710, 12u32, l695)?;
                                                        ops::i32_store(vm, 0, l710, 16u32, l697)?;
                                                        ops::i32_store(vm, 0, l710, 20u32, l699)?;
                                                        ops::i32_store(vm, 0, l710, 24u32, l701)?;
                                                        ops::i32_store(vm, 0, l710, 28u32, l703)?;
                                                        ops::i32_store(vm, 0, l710, 32u32, l705)?;
                                                        ops::i32_store(vm, 0, l710, 36u32, l707)?;
                                                        ops::i32_store(vm, 0, l710, 40u32, l709)?;
                                                        l711 = l710;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l712 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l712, 0u32, l683)?;
                                                        ops::i32_store(vm, 0, l712, 4u32, l711)?;
                                                        s_i32_0 = l712;
                                                    }
                                                }
                                                l713 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l713, 0u32)?;
                                                'blk_170: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l713, 4u32)?;
                                                        l714 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l714, 5u32)?;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l715 = s_i32_0;
                                                l716 = l677;
                                                s_i32_1 = ops::i32_load(vm, 0, l545, 4u32)?;
                                                'blk_171: {
                                                    if ops::i64_lt_u(l716, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l717 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l545, l716, host)?;
                                                        l718 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l719 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l719, 0u32, l717)?;
                                                        ops::i32_store8(vm, 0, l719, 1u32, l718)?;
                                                        s_i32_0 = l719;
                                                    } else {
                                                        l720 = 0i32;
                                                        l721 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l722 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l722, 0u32, l720)?;
                                                        ops::i32_store8(vm, 0, l722, 1u32, l721)?;
                                                        s_i32_0 = l722;
                                                    }
                                                }
                                                l723 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l723, 0u32)?;
                                                'blk_172: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l723, 1u32)?;
                                                        l724 = s_i32_0;
                                                        s_i32_0 = l724;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l725 = s_i32_0;
                                                'blk_173: {
                                                    if ops::i32_eqz(l715) != 0 {
                                                        s_i32_0 = ops::i32_eqz(l725);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_174: {
                                                    if s_i32_0 != 0 {
                                                        l726 = l677;
                                                        l727 = 1i32;
                                                        s_i32_1 = ops::i32_load(vm, 0, l545, 4u32)?;
                                                        'blk_175: {
                                                            if ops::i64_lt_u(l726, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l545, l726, l727, host)?;
                                                                l728 = 1i32;
                                                                l729 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l730 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l730, 0u32, l728)?;
                                                                ops::i32_store8(vm, 0, l730, 1u32, l729)?;
                                                                s_i32_0 = l730;
                                                            } else {
                                                                l731 = 0i32;
                                                                l732 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l733 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l733, 0u32, l731)?;
                                                                ops::i32_store8(vm, 0, l733, 1u32, l732)?;
                                                                s_i32_0 = l733;
                                                            }
                                                        }
                                                        l734 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l734, 0u32)?;
                                                        'blk_176: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l734, 1u32)?;
                                                                l735 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l546, l677, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l676 = ops::i32_add(l676, 1i32);
                                            continue 'blk_167;
                                            break 'blk_167;
                                        }
                                    }
                                } else {
                                }
                            }
                            continue 'blk_154;
                            break 'blk_154;
                        }
                    }
                } else {
                }
            }
            l506 = ops::i64_add(l506, 1i64);
            continue 'blk_136;
            break 'blk_136;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 36usize, -1i64, l341, host)?;
    l736 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l341, host)?;
    l737 = s_i32_0;
    l738 = 0i64;
    'blk_177: {
        'blk_178: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l738, l341)) != 0 {
                break 'blk_177;
            }
            l739 = l340;
            l740 = l738;
            s_i32_1 = ops::i32_load(vm, 0, l739, 4u32)?;
            'blk_179: {
                if ops::i64_lt_u(l740, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l741 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l739, l740, host)?;
                    l742 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l743 = s_i32_0;
                    ops::i32_store8(vm, 0, l743, 0u32, l741)?;
                    ops::i32_store(vm, 0, l743, 4u32, l742)?;
                    s_i32_0 = l743;
                } else {
                    l744 = 0i32;
                    l745 = 0i32;
                    l746 = 0i32;
                    l747 = 0i32;
                    l748 = 0i32;
                    l749 = 0i32;
                    l750 = 0i32;
                    l751 = 0i64;
                    l752 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l753 = s_i32_0;
                    ops::i64_store(vm, 0, l753, 0u32, l751)?;
                    ops::i64_store(vm, 0, l753, 8u32, l752)?;
                    l754 = l753;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l755 = s_i32_0;
                    ops::i32_store(vm, 0, l755, 0u32, ops::i32_add(l755, 16i32))?;
                    ops::i32_store(vm, 0, l755, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l755, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l755, 12u32, 1i32)?;
                    l756 = l755;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l757 = s_i32_0;
                    ops::i32_store(vm, 0, l757, 0u32, ops::i32_add(l757, 16i32))?;
                    ops::i32_store(vm, 0, l757, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l757, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l757, 12u32, 1i32)?;
                    l758 = l757;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l759 = s_i32_0;
                    ops::i32_store(vm, 0, l759, 0u32, ops::i32_add(l759, 16i32))?;
                    ops::i32_store(vm, 0, l759, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l759, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l759, 12u32, 1i32)?;
                    l760 = l759;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l761 = s_i32_0;
                    ops::i32_store(vm, 0, l761, 0u32, ops::i32_add(l761, 16i32))?;
                    ops::i32_store(vm, 0, l761, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l761, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l761, 12u32, 1i32)?;
                    l762 = l761;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l763 = s_i32_0;
                    ops::i32_store(vm, 0, l763, 0u32, ops::i32_add(l763, 16i32))?;
                    ops::i32_store(vm, 0, l763, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l763, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l763, 12u32, 1i32)?;
                    l764 = l763;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l765 = s_i32_0;
                    ops::i32_store(vm, 0, l765, 0u32, ops::i32_add(l765, 16i32))?;
                    ops::i32_store(vm, 0, l765, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l765, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l765, 12u32, 1i32)?;
                    l766 = l765;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l767 = s_i32_0;
                    ops::i32_store(vm, 0, l767, 0u32, ops::i32_add(l767, 16i32))?;
                    ops::i32_store(vm, 0, l767, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l767, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l767, 12u32, 1i32)?;
                    l768 = l767;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l769 = s_i32_0;
                    ops::i32_store(vm, 0, l769, 0u32, ops::i32_add(l769, 16i32))?;
                    ops::i32_store(vm, 0, l769, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l769, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l769, 12u32, 1i32)?;
                    l770 = l769;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l771 = s_i32_0;
                    ops::i32_store8(vm, 0, l771, 0u32, l745)?;
                    ops::i32_store8(vm, 0, l771, 1u32, l746)?;
                    ops::i32_store8(vm, 0, l771, 2u32, l747)?;
                    ops::i32_store8(vm, 0, l771, 3u32, l748)?;
                    ops::i32_store8(vm, 0, l771, 4u32, l749)?;
                    ops::i32_store8(vm, 0, l771, 5u32, l750)?;
                    ops::i32_store(vm, 0, l771, 8u32, l754)?;
                    ops::i32_store(vm, 0, l771, 12u32, l756)?;
                    ops::i32_store(vm, 0, l771, 16u32, l758)?;
                    ops::i32_store(vm, 0, l771, 20u32, l760)?;
                    ops::i32_store(vm, 0, l771, 24u32, l762)?;
                    ops::i32_store(vm, 0, l771, 28u32, l764)?;
                    ops::i32_store(vm, 0, l771, 32u32, l766)?;
                    ops::i32_store(vm, 0, l771, 36u32, l768)?;
                    ops::i32_store(vm, 0, l771, 40u32, l770)?;
                    l772 = l771;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l773 = s_i32_0;
                    ops::i32_store8(vm, 0, l773, 0u32, l744)?;
                    ops::i32_store(vm, 0, l773, 4u32, l772)?;
                    s_i32_0 = l773;
                }
            }
            vm.deduct_1(host)?;
            l774 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l774, 0u32)?;
            'blk_180: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l774, 4u32)?;
                    l775 = s_i32_0;
                    s_i32_0 = l775;
                } else {
                    break 'blk_177;
                }
            }
            l776 = s_i32_0;
            l777 = l738;
            s_i32_1 = ops::i32_load(vm, 0, l348, 4u32)?;
            'blk_181: {
                if ops::i64_lt_u(l777, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l778 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l348, l777, host)?;
                    l779 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l780 = s_i32_0;
                    ops::i32_store8(vm, 0, l780, 0u32, l778)?;
                    ops::i32_store8(vm, 0, l780, 1u32, l779)?;
                    s_i32_0 = l780;
                } else {
                    l781 = 0i32;
                    l782 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l783 = s_i32_0;
                    ops::i32_store8(vm, 0, l783, 0u32, l781)?;
                    ops::i32_store8(vm, 0, l783, 1u32, l782)?;
                    s_i32_0 = l783;
                }
            }
            l784 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l784, 0u32)?;
            'blk_182: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l784, 1u32)?;
                    l785 = s_i32_0;
                    s_i32_0 = l785;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l786 = s_i32_0;
            l787 = l738;
            s_i32_1 = ops::i32_load(vm, 0, l504, 4u32)?;
            'blk_183: {
                if ops::i64_lt_u(l787, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l788 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l504, l787, host)?;
                    l789 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l790 = s_i32_0;
                    ops::i32_store8(vm, 0, l790, 0u32, l788)?;
                    ops::i64_store(vm, 0, l790, 8u32, l789)?;
                    s_i32_0 = l790;
                } else {
                    l791 = 0i32;
                    l792 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l793 = s_i32_0;
                    ops::i32_store8(vm, 0, l793, 0u32, l791)?;
                    ops::i64_store(vm, 0, l793, 8u32, l792)?;
                    s_i32_0 = l793;
                }
            }
            l794 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l794, 0u32)?;
            'blk_184: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l794, 8u32)?;
                    l795 = s_i64_0;
                    s_i64_0 = l795;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l796 = s_i64_0;
            l797 = l738;
            s_i32_1 = ops::i32_load(vm, 0, l505, 4u32)?;
            'blk_185: {
                if ops::i64_lt_u(l797, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l798 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l505, l797, host)?;
                    l799 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l800 = s_i32_0;
                    ops::i32_store8(vm, 0, l800, 0u32, l798)?;
                    ops::i64_store(vm, 0, l800, 8u32, l799)?;
                    s_i32_0 = l800;
                } else {
                    l801 = 0i32;
                    l802 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l803 = s_i32_0;
                    ops::i32_store8(vm, 0, l803, 0u32, l801)?;
                    ops::i64_store(vm, 0, l803, 8u32, l802)?;
                    s_i32_0 = l803;
                }
            }
            l804 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l804, 0u32)?;
            'blk_186: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l804, 8u32)?;
                    l805 = s_i64_0;
                    s_i64_0 = l805;
                } else {
                    s_i64_0 = -1i64;
                }
            }
            l806 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l776, 5u32)?;
            'blk_187: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    'blk_188: {
                        if ops::i32_eqz(l786) != 0 {
                            'blk_189: {
                                if ops::i64_eq(l796, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l806, -1i64);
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
            'blk_190: {
                if s_i32_0 != 0 {
                    l807 = l340;
                    l808 = l806;
                    s_i32_1 = ops::i32_load(vm, 0, l807, 4u32)?;
                    'blk_191: {
                        if ops::i64_lt_u(l808, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l809 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l807, l808, host)?;
                            l810 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l811 = s_i32_0;
                            ops::i32_store8(vm, 0, l811, 0u32, l809)?;
                            ops::i32_store(vm, 0, l811, 4u32, l810)?;
                            s_i32_0 = l811;
                        } else {
                            l812 = 0i32;
                            l813 = 0i32;
                            l814 = 0i32;
                            l815 = 0i32;
                            l816 = 0i32;
                            l817 = 0i32;
                            l818 = 0i32;
                            l819 = 0i64;
                            l820 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l821 = s_i32_0;
                            ops::i64_store(vm, 0, l821, 0u32, l819)?;
                            ops::i64_store(vm, 0, l821, 8u32, l820)?;
                            l822 = l821;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l823 = s_i32_0;
                            ops::i32_store(vm, 0, l823, 0u32, ops::i32_add(l823, 16i32))?;
                            ops::i32_store(vm, 0, l823, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l823, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l823, 12u32, 1i32)?;
                            l824 = l823;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l825 = s_i32_0;
                            ops::i32_store(vm, 0, l825, 0u32, ops::i32_add(l825, 16i32))?;
                            ops::i32_store(vm, 0, l825, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l825, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l825, 12u32, 1i32)?;
                            l826 = l825;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l827 = s_i32_0;
                            ops::i32_store(vm, 0, l827, 0u32, ops::i32_add(l827, 16i32))?;
                            ops::i32_store(vm, 0, l827, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l827, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l827, 12u32, 1i32)?;
                            l828 = l827;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l829 = s_i32_0;
                            ops::i32_store(vm, 0, l829, 0u32, ops::i32_add(l829, 16i32))?;
                            ops::i32_store(vm, 0, l829, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l829, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l829, 12u32, 1i32)?;
                            l830 = l829;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l831 = s_i32_0;
                            ops::i32_store(vm, 0, l831, 0u32, ops::i32_add(l831, 16i32))?;
                            ops::i32_store(vm, 0, l831, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l831, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l831, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l832 = l831;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l833 = s_i32_0;
                            ops::i32_store(vm, 0, l833, 0u32, ops::i32_add(l833, 16i32))?;
                            ops::i32_store(vm, 0, l833, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l833, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l833, 12u32, 1i32)?;
                            l834 = l833;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l835 = s_i32_0;
                            ops::i32_store(vm, 0, l835, 0u32, ops::i32_add(l835, 16i32))?;
                            ops::i32_store(vm, 0, l835, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l835, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l835, 12u32, 1i32)?;
                            l836 = l835;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l837 = s_i32_0;
                            ops::i32_store(vm, 0, l837, 0u32, ops::i32_add(l837, 16i32))?;
                            ops::i32_store(vm, 0, l837, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l837, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l837, 12u32, 1i32)?;
                            l838 = l837;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l839 = s_i32_0;
                            ops::i32_store8(vm, 0, l839, 0u32, l813)?;
                            ops::i32_store8(vm, 0, l839, 1u32, l814)?;
                            ops::i32_store8(vm, 0, l839, 2u32, l815)?;
                            ops::i32_store8(vm, 0, l839, 3u32, l816)?;
                            ops::i32_store8(vm, 0, l839, 4u32, l817)?;
                            ops::i32_store8(vm, 0, l839, 5u32, l818)?;
                            ops::i32_store(vm, 0, l839, 8u32, l822)?;
                            ops::i32_store(vm, 0, l839, 12u32, l824)?;
                            ops::i32_store(vm, 0, l839, 16u32, l826)?;
                            ops::i32_store(vm, 0, l839, 20u32, l828)?;
                            ops::i32_store(vm, 0, l839, 24u32, l830)?;
                            ops::i32_store(vm, 0, l839, 28u32, l832)?;
                            ops::i32_store(vm, 0, l839, 32u32, l834)?;
                            ops::i32_store(vm, 0, l839, 36u32, l836)?;
                            ops::i32_store(vm, 0, l839, 40u32, l838)?;
                            l840 = l839;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l841 = s_i32_0;
                            ops::i32_store8(vm, 0, l841, 0u32, l812)?;
                            ops::i32_store(vm, 0, l841, 4u32, l840)?;
                            s_i32_0 = l841;
                        }
                    }
                    l842 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l842, 0u32)?;
                    'blk_192: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l842, 4u32)?;
                            l843 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l843, 0u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l776, 0u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l844 = s_i32_0;
                    'blk_193: {
                        if l844 != 0 {
                            l845 = l738;
                            l846 = l806;
                            s_i32_1 = ops::i32_load(vm, 0, l736, 4u32)?;
                            'blk_194: {
                                if ops::i64_lt_u(l845, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 37usize, l736, l845, l846, host)?;
                                    l847 = 1i32;
                                    l848 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l849 = s_i32_0;
                                    ops::i32_store8(vm, 0, l849, 0u32, l847)?;
                                    ops::i32_store8(vm, 0, l849, 1u32, l848)?;
                                    s_i32_0 = l849;
                                } else {
                                    l850 = 0i32;
                                    l851 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l852 = s_i32_0;
                                    ops::i32_store8(vm, 0, l852, 0u32, l850)?;
                                    ops::i32_store8(vm, 0, l852, 1u32, l851)?;
                                    s_i32_0 = l852;
                                }
                            }
                            l853 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l853, 0u32)?;
                            'blk_195: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l853, 1u32)?;
                                    l854 = s_i32_0;
                                }
                            }
                            l855 = l738;
                            l856 = 1i32;
                            s_i32_1 = ops::i32_load(vm, 0, l737, 4u32)?;
                            'blk_196: {
                                if ops::i64_lt_u(l855, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l737, l855, l856, host)?;
                                    l857 = 1i32;
                                    l858 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l859 = s_i32_0;
                                    ops::i32_store8(vm, 0, l859, 0u32, l857)?;
                                    ops::i32_store8(vm, 0, l859, 1u32, l858)?;
                                    s_i32_0 = l859;
                                } else {
                                    l860 = 0i32;
                                    l861 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l862 = s_i32_0;
                                    ops::i32_store8(vm, 0, l862, 0u32, l860)?;
                                    ops::i32_store8(vm, 0, l862, 1u32, l861)?;
                                    s_i32_0 = l862;
                                }
                            }
                            l863 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l863, 0u32)?;
                            'blk_197: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l863, 1u32)?;
                                    l864 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l738 = ops::i64_add(l738, 1i64);
            continue 'blk_178;
            break 'blk_178;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l341, host)?;
    l865 = s_i32_0;
    l866 = 0i64;
    'blk_198: {
        'blk_199: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l866, l341)) != 0 {
                break 'blk_198;
            }
            l867 = l866;
            s_i32_1 = ops::i32_load(vm, 0, l737, 4u32)?;
            'blk_200: {
                if ops::i64_lt_u(l867, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l868 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l737, l867, host)?;
                    l869 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l870 = s_i32_0;
                    ops::i32_store8(vm, 0, l870, 0u32, l868)?;
                    ops::i32_store8(vm, 0, l870, 1u32, l869)?;
                    s_i32_0 = l870;
                } else {
                    l871 = 0i32;
                    l872 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l873 = s_i32_0;
                    ops::i32_store8(vm, 0, l873, 0u32, l871)?;
                    ops::i32_store8(vm, 0, l873, 1u32, l872)?;
                    s_i32_0 = l873;
                }
            }
            l874 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l874, 0u32)?;
            'blk_201: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l874, 1u32)?;
                    l875 = s_i32_0;
                    s_i32_0 = l875;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l876 = s_i32_0;
            'blk_202: {
                if ops::i32_eqz(l876) != 0 {
                    l877 = l340;
                    l878 = l866;
                    s_i32_1 = ops::i32_load(vm, 0, l877, 4u32)?;
                    'blk_203: {
                        if ops::i64_lt_u(l878, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l879 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l877, l878, host)?;
                            l880 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l881 = s_i32_0;
                            ops::i32_store8(vm, 0, l881, 0u32, l879)?;
                            ops::i32_store(vm, 0, l881, 4u32, l880)?;
                            s_i32_0 = l881;
                        } else {
                            l882 = 0i32;
                            l883 = 0i32;
                            l884 = 0i32;
                            l885 = 0i32;
                            l886 = 0i32;
                            l887 = 0i32;
                            l888 = 0i32;
                            l889 = 0i64;
                            l890 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l891 = s_i32_0;
                            ops::i64_store(vm, 0, l891, 0u32, l889)?;
                            ops::i64_store(vm, 0, l891, 8u32, l890)?;
                            l892 = l891;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l893 = s_i32_0;
                            ops::i32_store(vm, 0, l893, 0u32, ops::i32_add(l893, 16i32))?;
                            ops::i32_store(vm, 0, l893, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l893, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l893, 12u32, 1i32)?;
                            l894 = l893;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l895 = s_i32_0;
                            ops::i32_store(vm, 0, l895, 0u32, ops::i32_add(l895, 16i32))?;
                            ops::i32_store(vm, 0, l895, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l895, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l895, 12u32, 1i32)?;
                            l896 = l895;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l897 = s_i32_0;
                            ops::i32_store(vm, 0, l897, 0u32, ops::i32_add(l897, 16i32))?;
                            ops::i32_store(vm, 0, l897, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l897, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l897, 12u32, 1i32)?;
                            l898 = l897;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l899 = s_i32_0;
                            ops::i32_store(vm, 0, l899, 0u32, ops::i32_add(l899, 16i32))?;
                            ops::i32_store(vm, 0, l899, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l899, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l899, 12u32, 1i32)?;
                            l900 = l899;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l901 = s_i32_0;
                            ops::i32_store(vm, 0, l901, 0u32, ops::i32_add(l901, 16i32))?;
                            ops::i32_store(vm, 0, l901, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l901, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l901, 12u32, 1i32)?;
                            l902 = l901;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l903 = s_i32_0;
                            ops::i32_store(vm, 0, l903, 0u32, ops::i32_add(l903, 16i32))?;
                            ops::i32_store(vm, 0, l903, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l903, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l903, 12u32, 1i32)?;
                            l904 = l903;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l905 = s_i32_0;
                            ops::i32_store(vm, 0, l905, 0u32, ops::i32_add(l905, 16i32))?;
                            ops::i32_store(vm, 0, l905, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l905, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l905, 12u32, 1i32)?;
                            l906 = l905;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l907 = s_i32_0;
                            ops::i32_store(vm, 0, l907, 0u32, ops::i32_add(l907, 16i32))?;
                            ops::i32_store(vm, 0, l907, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l907, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l907, 12u32, 1i32)?;
                            l908 = l907;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l909 = s_i32_0;
                            ops::i32_store8(vm, 0, l909, 0u32, l883)?;
                            ops::i32_store8(vm, 0, l909, 1u32, l884)?;
                            ops::i32_store8(vm, 0, l909, 2u32, l885)?;
                            ops::i32_store8(vm, 0, l909, 3u32, l886)?;
                            ops::i32_store8(vm, 0, l909, 4u32, l887)?;
                            ops::i32_store8(vm, 0, l909, 5u32, l888)?;
                            ops::i32_store(vm, 0, l909, 8u32, l892)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l909, 12u32, l894)?;
                            ops::i32_store(vm, 0, l909, 16u32, l896)?;
                            ops::i32_store(vm, 0, l909, 20u32, l898)?;
                            ops::i32_store(vm, 0, l909, 24u32, l900)?;
                            ops::i32_store(vm, 0, l909, 28u32, l902)?;
                            ops::i32_store(vm, 0, l909, 32u32, l904)?;
                            ops::i32_store(vm, 0, l909, 36u32, l906)?;
                            ops::i32_store(vm, 0, l909, 40u32, l908)?;
                            l910 = l909;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l911 = s_i32_0;
                            ops::i32_store8(vm, 0, l911, 0u32, l882)?;
                            ops::i32_store(vm, 0, l911, 4u32, l910)?;
                            s_i32_0 = l911;
                        }
                    }
                    l912 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l912, 0u32)?;
                    'blk_204: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l912, 4u32)?;
                            l913 = s_i32_0;
                            s_i32_0 = l913;
                        } else {
                            break 'blk_198;
                        }
                    }
                    l914 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                    l915 = s_i32_0;
                    l916 = 0i64;
                    'blk_205: {
                        'blk_206: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l916, l341)) != 0 {
                                break 'blk_205;
                            }
                            l917 = l916;
                            s_i32_1 = ops::i32_load(vm, 0, l736, 4u32)?;
                            'blk_207: {
                                if ops::i64_lt_u(l917, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l918 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l736, l917, host)?;
                                    l919 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l920 = s_i32_0;
                                    ops::i32_store8(vm, 0, l920, 0u32, l918)?;
                                    ops::i64_store(vm, 0, l920, 8u32, l919)?;
                                    s_i32_0 = l920;
                                } else {
                                    l921 = 0i32;
                                    l922 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l923 = s_i32_0;
                                    ops::i32_store8(vm, 0, l923, 0u32, l921)?;
                                    ops::i64_store(vm, 0, l923, 8u32, l922)?;
                                    s_i32_0 = l923;
                                }
                            }
                            l924 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l924, 0u32)?;
                            'blk_208: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l924, 8u32)?;
                                    l925 = s_i64_0;
                                    s_i64_0 = l925;
                                } else {
                                    s_i64_0 = -1i64;
                                }
                            }
                            l926 = s_i64_0;
                            'blk_209: {
                                if ops::i64_eq(l926, l866) != 0 {
                                    l927 = l340;
                                    l928 = l916;
                                    s_i32_1 = ops::i32_load(vm, 0, l927, 4u32)?;
                                    'blk_210: {
                                        if ops::i64_lt_u(l928, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l929 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l927, l928, host)?;
                                            l930 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l931 = s_i32_0;
                                            ops::i32_store8(vm, 0, l931, 0u32, l929)?;
                                            ops::i32_store(vm, 0, l931, 4u32, l930)?;
                                            s_i32_0 = l931;
                                        } else {
                                            l932 = 0i32;
                                            l933 = 0i32;
                                            l934 = 0i32;
                                            l935 = 0i32;
                                            l936 = 0i32;
                                            l937 = 0i32;
                                            l938 = 0i32;
                                            l939 = 0i64;
                                            l940 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l941 = s_i32_0;
                                            ops::i64_store(vm, 0, l941, 0u32, l939)?;
                                            ops::i64_store(vm, 0, l941, 8u32, l940)?;
                                            l942 = l941;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l943 = s_i32_0;
                                            ops::i32_store(vm, 0, l943, 0u32, ops::i32_add(l943, 16i32))?;
                                            ops::i32_store(vm, 0, l943, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l943, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l943, 12u32, 1i32)?;
                                            l944 = l943;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l945 = s_i32_0;
                                            ops::i32_store(vm, 0, l945, 0u32, ops::i32_add(l945, 16i32))?;
                                            ops::i32_store(vm, 0, l945, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l945, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l945, 12u32, 1i32)?;
                                            l946 = l945;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l947 = s_i32_0;
                                            ops::i32_store(vm, 0, l947, 0u32, ops::i32_add(l947, 16i32))?;
                                            ops::i32_store(vm, 0, l947, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l947, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l947, 12u32, 1i32)?;
                                            l948 = l947;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l949 = s_i32_0;
                                            ops::i32_store(vm, 0, l949, 0u32, ops::i32_add(l949, 16i32))?;
                                            ops::i32_store(vm, 0, l949, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l949, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l949, 12u32, 1i32)?;
                                            l950 = l949;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l951 = s_i32_0;
                                            ops::i32_store(vm, 0, l951, 0u32, ops::i32_add(l951, 16i32))?;
                                            ops::i32_store(vm, 0, l951, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l951, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l951, 12u32, 1i32)?;
                                            l952 = l951;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l953 = s_i32_0;
                                            ops::i32_store(vm, 0, l953, 0u32, ops::i32_add(l953, 16i32))?;
                                            ops::i32_store(vm, 0, l953, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l953, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l953, 12u32, 1i32)?;
                                            l954 = l953;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l955 = s_i32_0;
                                            ops::i32_store(vm, 0, l955, 0u32, ops::i32_add(l955, 16i32))?;
                                            ops::i32_store(vm, 0, l955, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l955, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l955, 12u32, 1i32)?;
                                            l956 = l955;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l957 = s_i32_0;
                                            ops::i32_store(vm, 0, l957, 0u32, ops::i32_add(l957, 16i32))?;
                                            ops::i32_store(vm, 0, l957, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l957, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l957, 12u32, 1i32)?;
                                            l958 = l957;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l959 = s_i32_0;
                                            ops::i32_store8(vm, 0, l959, 0u32, l933)?;
                                            ops::i32_store8(vm, 0, l959, 1u32, l934)?;
                                            ops::i32_store8(vm, 0, l959, 2u32, l935)?;
                                            ops::i32_store8(vm, 0, l959, 3u32, l936)?;
                                            ops::i32_store8(vm, 0, l959, 4u32, l937)?;
                                            ops::i32_store8(vm, 0, l959, 5u32, l938)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l959, 8u32, l942)?;
                                            ops::i32_store(vm, 0, l959, 12u32, l944)?;
                                            ops::i32_store(vm, 0, l959, 16u32, l946)?;
                                            ops::i32_store(vm, 0, l959, 20u32, l948)?;
                                            ops::i32_store(vm, 0, l959, 24u32, l950)?;
                                            ops::i32_store(vm, 0, l959, 28u32, l952)?;
                                            ops::i32_store(vm, 0, l959, 32u32, l954)?;
                                            ops::i32_store(vm, 0, l959, 36u32, l956)?;
                                            ops::i32_store(vm, 0, l959, 40u32, l958)?;
                                            l960 = l959;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l961 = s_i32_0;
                                            ops::i32_store8(vm, 0, l961, 0u32, l932)?;
                                            ops::i32_store(vm, 0, l961, 4u32, l960)?;
                                            s_i32_0 = l961;
                                        }
                                    }
                                    l962 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l962, 0u32)?;
                                    'blk_211: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l962, 4u32)?;
                                            l963 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l915, l963, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l916 = ops::i64_add(l916, 1i64);
                            continue 'blk_206;
                            break 'blk_206;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l915, 4u32)?;
                    'blk_212: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l865, l914, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l915, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 38usize, l914, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l865, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            l866 = ops::i64_add(l866, 1i64);
            continue 'blk_199;
            break 'blk_199;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l865, host)?;
    l964 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l964, 4u32)?;
    l965 = ops::i64_extend_i32_u(s_i32_0);
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l964, host)?;
    l966 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l965, host)?;
    l967 = s_i32_0;
    l968 = 0i64;
    'blk_213: {
        'blk_214: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l968, l965)) != 0 {
                break 'blk_213;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l965, host)?;
            l969 = s_i32_0;
            l970 = l968;
            l971 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l969, 4u32)?;
            'blk_215: {
                if ops::i64_lt_u(l970, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l969, l970, l971, host)?;
                    l972 = 1i32;
                    l973 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l974 = s_i32_0;
                    ops::i32_store8(vm, 0, l974, 0u32, l972)?;
                    ops::i32_store8(vm, 0, l974, 1u32, l973)?;
                    s_i32_0 = l974;
                } else {
                    l975 = 0i32;
                    l976 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l977 = s_i32_0;
                    ops::i32_store8(vm, 0, l977, 0u32, l975)?;
                    ops::i32_store8(vm, 0, l977, 1u32, l976)?;
                    s_i32_0 = l977;
                }
            }
            l978 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l978, 0u32)?;
            'blk_216: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l978, 1u32)?;
                    l979 = s_i32_0;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 28usize, 8i64, host)?;
            l980 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l980, l968, host)?;
            l981 = 0i64;
            'blk_217: {
                'blk_218: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l980, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l981, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_217;
                    }
                    l982 = l981;
                    s_i32_1 = ops::i32_load(vm, 0, l980, 4u32)?;
                    'blk_219: {
                        if ops::i64_lt_u(l982, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l983 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 35usize, l980, l982, host)?;
                            l984 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l985 = s_i32_0;
                            ops::i32_store8(vm, 0, l985, 0u32, l983)?;
                            ops::i64_store(vm, 0, l985, 8u32, l984)?;
                            s_i32_0 = l985;
                        } else {
                            l986 = 0i32;
                            l987 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l988 = s_i32_0;
                            ops::i32_store8(vm, 0, l988, 0u32, l986)?;
                            ops::i64_store(vm, 0, l988, 8u32, l987)?;
                            s_i32_0 = l988;
                        }
                    }
                    l989 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l989, 0u32)?;
                    'blk_220: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l989, 8u32)?;
                            l990 = s_i64_0;
                            s_i64_0 = l990;
                        } else {
                            break 'blk_217;
                        }
                    }
                    l991 = s_i64_0;
                    l981 = ops::i64_add(l981, 1i64);
                    l992 = l966;
                    l993 = l991;
                    s_i32_1 = ops::i32_load(vm, 0, l992, 4u32)?;
                    'blk_221: {
                        if ops::i64_lt_u(l993, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l994 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l992, l993, host)?;
                            l995 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l996 = s_i32_0;
                            ops::i32_store8(vm, 0, l996, 0u32, l994)?;
                            ops::i32_store(vm, 0, l996, 4u32, l995)?;
                            s_i32_0 = l996;
                        } else {
                            l997 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l998 = s_i32_0;
                            ops::i32_store(vm, 0, l998, 0u32, ops::i32_add(l998, 16i32))?;
                            ops::i32_store(vm, 0, l998, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l998, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l998, 12u32, 1i32)?;
                            l999 = l998;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1000 = s_i32_0;
                            ops::i32_store8(vm, 0, l1000, 0u32, l997)?;
                            ops::i32_store(vm, 0, l1000, 4u32, l999)?;
                            s_i32_0 = l1000;
                        }
                    }
                    l1001 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1001, 0u32)?;
                    'blk_222: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1001, 4u32)?;
                            l1002 = s_i32_0;
                            l1003 = l1002;
                            s_i32_0 = ops::i32_load(vm, 0, l1003, 0u32)?;
                            l1004 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l1003, 4u32)?;
                            l1005 = s_i32_0;
                            l1006 = 0i32;
                            'blk_223: {
                                'blk_224: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l1006, l1005) != 0 {
                                        break 'blk_223;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1004, ops::i32_mul(l1006, 8i32)), 0u32)?;
                                    l1007 = s_i64_0;
                                    'blk_225: {
                                        l1008 = l1007;
                                        s_i32_1 = ops::i32_load(vm, 0, l969, 4u32)?;
                                        'blk_226: {
                                            if ops::i64_lt_u(l1008, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l1009 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l969, l1008, host)?;
                                                l1010 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l1011 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1011, 0u32, l1009)?;
                                                ops::i32_store8(vm, 0, l1011, 1u32, l1010)?;
                                                s_i32_0 = l1011;
                                            } else {
                                                l1012 = 0i32;
                                                l1013 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l1014 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1014, 0u32, l1012)?;
                                                ops::i32_store8(vm, 0, l1014, 1u32, l1013)?;
                                                s_i32_0 = l1014;
                                            }
                                        }
                                        l1015 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1015, 0u32)?;
                                        'blk_227: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1015, 1u32)?;
                                                l1016 = s_i32_0;
                                                s_i32_0 = l1016;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l1017 = s_i32_0;
                                        'blk_228: {
                                            if ops::i32_eqz(l1017) != 0 {
                                                l1018 = l1007;
                                                l1019 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l969, 4u32)?;
                                                'blk_229: {
                                                    if ops::i64_lt_u(l1018, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l969, l1018, l1019, host)?;
                                                        l1020 = 1i32;
                                                        l1021 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1022 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1022, 0u32, l1020)?;
                                                        ops::i32_store8(vm, 0, l1022, 1u32, l1021)?;
                                                        s_i32_0 = l1022;
                                                    } else {
                                                        l1023 = 0i32;
                                                        l1024 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1025 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1025, 0u32, l1023)?;
                                                        ops::i32_store8(vm, 0, l1025, 1u32, l1024)?;
                                                        s_i32_0 = l1025;
                                                    }
                                                }
                                                l1026 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1026, 0u32)?;
                                                'blk_230: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1026, 1u32)?;
                                                        l1027 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l980, l1007, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l1006 = ops::i32_add(l1006, 1i32);
                                    continue 'blk_224;
                                    break 'blk_224;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_218;
                    break 'blk_218;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l969, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l967, s_i32_1, host)?;
            l968 = ops::i64_add(l968, 1i64);
            continue 'blk_214;
            break 'blk_214;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l967, host)?;
    l1028 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l965, host)?;
    l1029 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l965, host)?;
    l1030 = s_i32_0;
    l1031 = 0i64;
    'blk_231: {
        'blk_232: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l1031, l965)) != 0 {
                break 'blk_231;
            }
            l1032 = l1031;
            s_i32_1 = ops::i32_load(vm, 0, l1029, 4u32)?;
            'blk_233: {
                if ops::i64_lt_u(l1032, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l1033 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1029, l1032, host)?;
                    l1034 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1035 = s_i32_0;
                    ops::i32_store8(vm, 0, l1035, 0u32, l1033)?;
                    ops::i32_store8(vm, 0, l1035, 1u32, l1034)?;
                    s_i32_0 = l1035;
                } else {
                    l1036 = 0i32;
                    l1037 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1038 = s_i32_0;
                    ops::i32_store8(vm, 0, l1038, 0u32, l1036)?;
                    ops::i32_store8(vm, 0, l1038, 1u32, l1037)?;
                    s_i32_0 = l1038;
                }
            }
            l1039 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1039, 0u32)?;
            'blk_234: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1039, 1u32)?;
                    l1040 = s_i32_0;
                    s_i32_0 = l1040;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l1041 = s_i32_0;
            'blk_235: {
                if ops::i32_eqz(l1041) != 0 {
                    l1042 = l1028;
                    l1043 = l1031;
                    s_i32_1 = ops::i32_load(vm, 0, l1042, 4u32)?;
                    'blk_236: {
                        if ops::i64_lt_u(l1043, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1044 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1042, l1043, host)?;
                            l1045 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1046 = s_i32_0;
                            ops::i32_store8(vm, 0, l1046, 0u32, l1044)?;
                            ops::i32_store(vm, 0, l1046, 4u32, l1045)?;
                            s_i32_0 = l1046;
                        } else {
                            l1047 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1048 = s_i32_0;
                            ops::i32_store(vm, 0, l1048, 0u32, ops::i32_add(l1048, 16i32))?;
                            ops::i32_store(vm, 0, l1048, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1048, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1048, 12u32, 1i32)?;
                            l1049 = l1048;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1050 = s_i32_0;
                            ops::i32_store8(vm, 0, l1050, 0u32, l1047)?;
                            ops::i32_store(vm, 0, l1050, 4u32, l1049)?;
                            s_i32_0 = l1050;
                        }
                    }
                    l1051 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1051, 0u32)?;
                    'blk_237: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1051, 4u32)?;
                            l1052 = s_i32_0;
                            s_i32_0 = l1052;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1053 = s_i32_0;
                            ops::i32_store(vm, 0, l1053, 0u32, ops::i32_add(l1053, 16i32))?;
                            ops::i32_store(vm, 0, l1053, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1053, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1053, 12u32, 1i32)?;
                            s_i32_0 = l1053;
                        }
                    }
                    l1054 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 28usize, 4i64, host)?;
                    l1055 = s_i32_0;
                    l1056 = l1031;
                    'blk_238: {
                        'blk_239: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l1056, l965)) != 0 {
                                break 'blk_238;
                            }
                            l1057 = l1056;
                            s_i32_1 = ops::i32_load(vm, 0, l1029, 4u32)?;
                            'blk_240: {
                                if ops::i64_lt_u(l1057, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1058 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1029, l1057, host)?;
                                    l1059 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1060 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1060, 0u32, l1058)?;
                                    ops::i32_store8(vm, 0, l1060, 1u32, l1059)?;
                                    s_i32_0 = l1060;
                                } else {
                                    l1061 = 0i32;
                                    l1062 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1063 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1063, 0u32, l1061)?;
                                    ops::i32_store8(vm, 0, l1063, 1u32, l1062)?;
                                    s_i32_0 = l1063;
                                }
                            }
                            l1064 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1064, 0u32)?;
                            'blk_241: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1064, 1u32)?;
                                    l1065 = s_i32_0;
                                    s_i32_0 = l1065;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l1066 = s_i32_0;
                            'blk_242: {
                                if ops::i32_eqz(l1066) != 0 {
                                    l1067 = l1054;
                                    l1068 = l1056;
                                    s_i32_1 = ops::i32_load(vm, 0, l1067, 4u32)?;
                                    'blk_243: {
                                        if ops::i64_lt_u(l1068, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1069 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1067, l1068, host)?;
                                            l1070 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1071 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1071, 0u32, l1069)?;
                                            ops::i32_store8(vm, 0, l1071, 1u32, l1070)?;
                                            s_i32_0 = l1071;
                                        } else {
                                            l1072 = 0i32;
                                            l1073 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1074 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1074, 0u32, l1072)?;
                                            ops::i32_store8(vm, 0, l1074, 1u32, l1073)?;
                                            s_i32_0 = l1074;
                                        }
                                    }
                                    l1075 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1075, 0u32)?;
                                    'blk_244: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1075, 1u32)?;
                                            l1076 = s_i32_0;
                                            s_i32_0 = l1076;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1077 = s_i32_0;
                                    l1078 = l1028;
                                    l1079 = l1056;
                                    s_i32_1 = ops::i32_load(vm, 0, l1078, 4u32)?;
                                    'blk_245: {
                                        if ops::i64_lt_u(l1079, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1080 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1078, l1079, host)?;
                                            l1081 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1082 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1082, 0u32, l1080)?;
                                            ops::i32_store(vm, 0, l1082, 4u32, l1081)?;
                                            s_i32_0 = l1082;
                                        } else {
                                            l1083 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1084 = s_i32_0;
                                            ops::i32_store(vm, 0, l1084, 0u32, ops::i32_add(l1084, 16i32))?;
                                            ops::i32_store(vm, 0, l1084, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1084, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1084, 12u32, 1i32)?;
                                            l1085 = l1084;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1086 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1086, 0u32, l1083)?;
                                            ops::i32_store(vm, 0, l1086, 4u32, l1085)?;
                                            s_i32_0 = l1086;
                                        }
                                    }
                                    l1087 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1087, 0u32)?;
                                    'blk_246: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1087, 4u32)?;
                                            l1088 = s_i32_0;
                                            s_i32_0 = l1088;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1089 = s_i32_0;
                                            ops::i32_store(vm, 0, l1089, 0u32, ops::i32_add(l1089, 16i32))?;
                                            ops::i32_store(vm, 0, l1089, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1089, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1089, 12u32, 1i32)?;
                                            s_i32_0 = l1089;
                                        }
                                    }
                                    l1090 = s_i32_0;
                                    l1091 = l1090;
                                    l1092 = l1031;
                                    s_i32_1 = ops::i32_load(vm, 0, l1091, 4u32)?;
                                    'blk_247: {
                                        if ops::i64_lt_u(l1092, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1093 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1091, l1092, host)?;
                                            l1094 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1095 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1095, 0u32, l1093)?;
                                            ops::i32_store8(vm, 0, l1095, 1u32, l1094)?;
                                            s_i32_0 = l1095;
                                        } else {
                                            l1096 = 0i32;
                                            l1097 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1098 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1098, 0u32, l1096)?;
                                            ops::i32_store8(vm, 0, l1098, 1u32, l1097)?;
                                            s_i32_0 = l1098;
                                        }
                                    }
                                    l1099 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1099, 0u32)?;
                                    'blk_248: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1099, 1u32)?;
                                            l1100 = s_i32_0;
                                            s_i32_0 = l1100;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1101 = s_i32_0;
                                    'blk_249: {
                                        if l1077 != 0 {
                                            s_i32_0 = l1101;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_250: {
                                        if s_i32_0 != 0 {
                                            l1102 = l1056;
                                            l1103 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l1029, 4u32)?;
                                            'blk_251: {
                                                if ops::i64_lt_u(l1102, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l1029, l1102, l1103, host)?;
                                                    l1104 = 1i32;
                                                    l1105 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1106 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1106, 0u32, l1104)?;
                                                    ops::i32_store8(vm, 0, l1106, 1u32, l1105)?;
                                                    s_i32_0 = l1106;
                                                } else {
                                                    l1107 = 0i32;
                                                    l1108 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1109 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1109, 0u32, l1107)?;
                                                    ops::i32_store8(vm, 0, l1109, 1u32, l1108)?;
                                                    s_i32_0 = l1109;
                                                }
                                            }
                                            l1110 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1110, 0u32)?;
                                            'blk_252: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1110, 1u32)?;
                                                    l1111 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 34usize, l1055, l1056, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l1056 = ops::i64_add(l1056, 1i64);
                            continue 'blk_239;
                            break 'blk_239;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1055, host)?;
                    l1112 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1112, 4u32)?;
                    'blk_253: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l1113 = l964;
                            l1114 = l1031;
                            s_i32_1 = ops::i32_load(vm, 0, l1113, 4u32)?;
                            'blk_254: {
                                if ops::i64_lt_u(l1114, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1115 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1113, l1114, host)?;
                                    l1116 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1117 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1117, 0u32, l1115)?;
                                    ops::i32_store(vm, 0, l1117, 4u32, l1116)?;
                                    s_i32_0 = l1117;
                                } else {
                                    l1118 = 0i32;
                                    l1119 = 0i32;
                                    l1120 = 0i32;
                                    l1121 = 0i32;
                                    l1122 = 0i32;
                                    l1123 = 0i32;
                                    l1124 = 0i32;
                                    l1125 = 0i64;
                                    l1126 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1127 = s_i32_0;
                                    ops::i64_store(vm, 0, l1127, 0u32, l1125)?;
                                    ops::i64_store(vm, 0, l1127, 8u32, l1126)?;
                                    l1128 = l1127;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1129 = s_i32_0;
                                    ops::i32_store(vm, 0, l1129, 0u32, ops::i32_add(l1129, 16i32))?;
                                    ops::i32_store(vm, 0, l1129, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1129, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1129, 12u32, 1i32)?;
                                    l1130 = l1129;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1131 = s_i32_0;
                                    ops::i32_store(vm, 0, l1131, 0u32, ops::i32_add(l1131, 16i32))?;
                                    ops::i32_store(vm, 0, l1131, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1131, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1131, 12u32, 1i32)?;
                                    l1132 = l1131;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1133 = s_i32_0;
                                    ops::i32_store(vm, 0, l1133, 0u32, ops::i32_add(l1133, 16i32))?;
                                    ops::i32_store(vm, 0, l1133, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1133, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1133, 12u32, 1i32)?;
                                    l1134 = l1133;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1135 = s_i32_0;
                                    ops::i32_store(vm, 0, l1135, 0u32, ops::i32_add(l1135, 16i32))?;
                                    ops::i32_store(vm, 0, l1135, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1135, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1135, 12u32, 1i32)?;
                                    l1136 = l1135;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1137 = s_i32_0;
                                    ops::i32_store(vm, 0, l1137, 0u32, ops::i32_add(l1137, 16i32))?;
                                    ops::i32_store(vm, 0, l1137, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1137, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1137, 12u32, 1i32)?;
                                    l1138 = l1137;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l1139 = s_i32_0;
                                    ops::i32_store(vm, 0, l1139, 0u32, ops::i32_add(l1139, 16i32))?;
                                    ops::i32_store(vm, 0, l1139, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1139, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1139, 12u32, 1i32)?;
                                    l1140 = l1139;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1141 = s_i32_0;
                                    ops::i32_store(vm, 0, l1141, 0u32, ops::i32_add(l1141, 16i32))?;
                                    ops::i32_store(vm, 0, l1141, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1141, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1141, 12u32, 1i32)?;
                                    l1142 = l1141;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1143 = s_i32_0;
                                    ops::i32_store(vm, 0, l1143, 0u32, ops::i32_add(l1143, 16i32))?;
                                    ops::i32_store(vm, 0, l1143, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1143, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1143, 12u32, 1i32)?;
                                    l1144 = l1143;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l1145 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1145, 0u32, l1119)?;
                                    ops::i32_store8(vm, 0, l1145, 1u32, l1120)?;
                                    ops::i32_store8(vm, 0, l1145, 2u32, l1121)?;
                                    ops::i32_store8(vm, 0, l1145, 3u32, l1122)?;
                                    ops::i32_store8(vm, 0, l1145, 4u32, l1123)?;
                                    ops::i32_store8(vm, 0, l1145, 5u32, l1124)?;
                                    ops::i32_store(vm, 0, l1145, 8u32, l1128)?;
                                    ops::i32_store(vm, 0, l1145, 12u32, l1130)?;
                                    ops::i32_store(vm, 0, l1145, 16u32, l1132)?;
                                    ops::i32_store(vm, 0, l1145, 20u32, l1134)?;
                                    ops::i32_store(vm, 0, l1145, 24u32, l1136)?;
                                    ops::i32_store(vm, 0, l1145, 28u32, l1138)?;
                                    ops::i32_store(vm, 0, l1145, 32u32, l1140)?;
                                    ops::i32_store(vm, 0, l1145, 36u32, l1142)?;
                                    ops::i32_store(vm, 0, l1145, 40u32, l1144)?;
                                    l1146 = l1145;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1147 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1147, 0u32, l1118)?;
                                    ops::i32_store(vm, 0, l1147, 4u32, l1146)?;
                                    s_i32_0 = l1147;
                                }
                            }
                            l1148 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1148, 0u32)?;
                            'blk_255: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1148, 4u32)?;
                                    l1149 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1030, l1149, host)?;
                                } else {
                                }
                            }
                        } else {
                            l1150 = 0i64;
                            l1151 = -1i64;
                            l1152 = -1i64;
                            l1153 = l1112;
                            s_i32_0 = ops::i32_load(vm, 0, l1153, 0u32)?;
                            l1154 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l1153, 4u32)?;
                            l1155 = s_i32_0;
                            l1156 = 0i32;
                            'blk_256: {
                                'blk_257: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l1156, l1155) != 0 {
                                        break 'blk_256;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1154, ops::i32_mul(l1156, 8i32)), 0u32)?;
                                    l1157 = s_i64_0;
                                    'blk_258: {
                                        l1158 = l964;
                                        l1159 = l1157;
                                        s_i32_1 = ops::i32_load(vm, 0, l1158, 4u32)?;
                                        'blk_259: {
                                            if ops::i64_lt_u(l1159, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l1160 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1158, l1159, host)?;
                                                l1161 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l1162 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1162, 0u32, l1160)?;
                                                ops::i32_store(vm, 0, l1162, 4u32, l1161)?;
                                                s_i32_0 = l1162;
                                            } else {
                                                l1163 = 0i32;
                                                l1164 = 0i32;
                                                l1165 = 0i32;
                                                l1166 = 0i32;
                                                l1167 = 0i32;
                                                l1168 = 0i32;
                                                l1169 = 0i32;
                                                l1170 = 0i64;
                                                l1171 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1172 = s_i32_0;
                                                ops::i64_store(vm, 0, l1172, 0u32, l1170)?;
                                                ops::i64_store(vm, 0, l1172, 8u32, l1171)?;
                                                l1173 = l1172;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1174 = s_i32_0;
                                                ops::i32_store(vm, 0, l1174, 0u32, ops::i32_add(l1174, 16i32))?;
                                                ops::i32_store(vm, 0, l1174, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1174, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1174, 12u32, 1i32)?;
                                                l1175 = l1174;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1176 = s_i32_0;
                                                ops::i32_store(vm, 0, l1176, 0u32, ops::i32_add(l1176, 16i32))?;
                                                ops::i32_store(vm, 0, l1176, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1176, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1176, 12u32, 1i32)?;
                                                l1177 = l1176;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1178 = s_i32_0;
                                                ops::i32_store(vm, 0, l1178, 0u32, ops::i32_add(l1178, 16i32))?;
                                                ops::i32_store(vm, 0, l1178, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1178, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1178, 12u32, 1i32)?;
                                                l1179 = l1178;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1180 = s_i32_0;
                                                ops::i32_store(vm, 0, l1180, 0u32, ops::i32_add(l1180, 16i32))?;
                                                ops::i32_store(vm, 0, l1180, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1180, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1180, 12u32, 1i32)?;
                                                l1181 = l1180;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1182 = s_i32_0;
                                                ops::i32_store(vm, 0, l1182, 0u32, ops::i32_add(l1182, 16i32))?;
                                                ops::i32_store(vm, 0, l1182, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1182, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1182, 12u32, 1i32)?;
                                                l1183 = l1182;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1184 = s_i32_0;
                                                ops::i32_store(vm, 0, l1184, 0u32, ops::i32_add(l1184, 16i32))?;
                                                ops::i32_store(vm, 0, l1184, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1184, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1184, 12u32, 1i32)?;
                                                l1185 = l1184;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1186 = s_i32_0;
                                                ops::i32_store(vm, 0, l1186, 0u32, ops::i32_add(l1186, 16i32))?;
                                                ops::i32_store(vm, 0, l1186, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1186, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1186, 12u32, 1i32)?;
                                                l1187 = l1186;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1188 = s_i32_0;
                                                ops::i32_store(vm, 0, l1188, 0u32, ops::i32_add(l1188, 16i32))?;
                                                ops::i32_store(vm, 0, l1188, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1188, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1188, 12u32, 1i32)?;
                                                l1189 = l1188;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l1190 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1190, 0u32, l1164)?;
                                                ops::i32_store8(vm, 0, l1190, 1u32, l1165)?;
                                                ops::i32_store8(vm, 0, l1190, 2u32, l1166)?;
                                                ops::i32_store8(vm, 0, l1190, 3u32, l1167)?;
                                                ops::i32_store8(vm, 0, l1190, 4u32, l1168)?;
                                                ops::i32_store8(vm, 0, l1190, 5u32, l1169)?;
                                                ops::i32_store(vm, 0, l1190, 8u32, l1173)?;
                                                ops::i32_store(vm, 0, l1190, 12u32, l1175)?;
                                                ops::i32_store(vm, 0, l1190, 16u32, l1177)?;
                                                ops::i32_store(vm, 0, l1190, 20u32, l1179)?;
                                                ops::i32_store(vm, 0, l1190, 24u32, l1181)?;
                                                ops::i32_store(vm, 0, l1190, 28u32, l1183)?;
                                                ops::i32_store(vm, 0, l1190, 32u32, l1185)?;
                                                ops::i32_store(vm, 0, l1190, 36u32, l1187)?;
                                                ops::i32_store(vm, 0, l1190, 40u32, l1189)?;
                                                l1191 = l1190;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l1192 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l1192, 0u32, l1163)?;
                                                ops::i32_store(vm, 0, l1192, 4u32, l1191)?;
                                                s_i32_0 = l1192;
                                            }
                                        }
                                        l1193 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1193, 0u32)?;
                                        'blk_260: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l1193, 4u32)?;
                                                l1194 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1194, 4u32)?;
                                                'blk_261: {
                                                    if s_i32_0 != 0 {
                                                        l1150 = ops::i64_add(l1150, 1i64);
                                                        'blk_262: {
                                                            if ops::i64_eq(l1151, -1i64) != 0 {
                                                                l1151 = l1157;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1194, 5u32)?;
                                                'blk_263: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i64_eq(l1152, -1i64);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_264: {
                                                    if s_i32_0 != 0 {
                                                        l1152 = l1157;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    }
                                    l1156 = ops::i32_add(l1156, 1i32);
                                    continue 'blk_257;
                                    break 'blk_257;
                                }
                            }
                            'blk_265: {
                                if ops::i64_gt_u(l1150, 1i64) != 0 {
                                    l1195 = l1112;
                                    s_i32_0 = ops::i32_load(vm, 0, l1195, 0u32)?;
                                    l1196 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1195, 4u32)?;
                                    l1197 = s_i32_0;
                                    l1198 = 0i32;
                                    'blk_266: {
                                        'blk_267: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l1198, l1197) != 0 {
                                                break 'blk_266;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1196, ops::i32_mul(l1198, 8i32)), 0u32)?;
                                            l1199 = s_i64_0;
                                            'blk_268: {
                                                l1200 = l964;
                                                l1201 = l1199;
                                                s_i32_1 = ops::i32_load(vm, 0, l1200, 4u32)?;
                                                'blk_269: {
                                                    if ops::i64_lt_u(l1201, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l1202 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1200, l1201, host)?;
                                                        l1203 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1204 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1204, 0u32, l1202)?;
                                                        ops::i32_store(vm, 0, l1204, 4u32, l1203)?;
                                                        s_i32_0 = l1204;
                                                    } else {
                                                        l1205 = 0i32;
                                                        l1206 = 0i32;
                                                        l1207 = 0i32;
                                                        l1208 = 0i32;
                                                        l1209 = 0i32;
                                                        l1210 = 0i32;
                                                        l1211 = 0i32;
                                                        l1212 = 0i64;
                                                        l1213 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1214 = s_i32_0;
                                                        ops::i64_store(vm, 0, l1214, 0u32, l1212)?;
                                                        ops::i64_store(vm, 0, l1214, 8u32, l1213)?;
                                                        l1215 = l1214;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1216 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1216, 0u32, ops::i32_add(l1216, 16i32))?;
                                                        ops::i32_store(vm, 0, l1216, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1216, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1216, 12u32, 1i32)?;
                                                        l1217 = l1216;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1218 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1218, 0u32, ops::i32_add(l1218, 16i32))?;
                                                        ops::i32_store(vm, 0, l1218, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1218, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1218, 12u32, 1i32)?;
                                                        l1219 = l1218;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1220 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1220, 0u32, ops::i32_add(l1220, 16i32))?;
                                                        ops::i32_store(vm, 0, l1220, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1220, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1220, 12u32, 1i32)?;
                                                        l1221 = l1220;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1222 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1222, 0u32, ops::i32_add(l1222, 16i32))?;
                                                        ops::i32_store(vm, 0, l1222, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1222, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1222, 12u32, 1i32)?;
                                                        l1223 = l1222;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1224 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1224, 0u32, ops::i32_add(l1224, 16i32))?;
                                                        ops::i32_store(vm, 0, l1224, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1224, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1224, 12u32, 1i32)?;
                                                        l1225 = l1224;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1226 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1226, 0u32, ops::i32_add(l1226, 16i32))?;
                                                        ops::i32_store(vm, 0, l1226, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1226, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1226, 12u32, 1i32)?;
                                                        l1227 = l1226;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1228 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1228, 0u32, ops::i32_add(l1228, 16i32))?;
                                                        ops::i32_store(vm, 0, l1228, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1228, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1228, 12u32, 1i32)?;
                                                        l1229 = l1228;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1230 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1230, 0u32, ops::i32_add(l1230, 16i32))?;
                                                        ops::i32_store(vm, 0, l1230, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1230, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1230, 12u32, 1i32)?;
                                                        l1231 = l1230;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l1232 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1232, 0u32, l1206)?;
                                                        ops::i32_store8(vm, 0, l1232, 1u32, l1207)?;
                                                        ops::i32_store8(vm, 0, l1232, 2u32, l1208)?;
                                                        ops::i32_store8(vm, 0, l1232, 3u32, l1209)?;
                                                        ops::i32_store8(vm, 0, l1232, 4u32, l1210)?;
                                                        ops::i32_store8(vm, 0, l1232, 5u32, l1211)?;
                                                        ops::i32_store(vm, 0, l1232, 8u32, l1215)?;
                                                        ops::i32_store(vm, 0, l1232, 12u32, l1217)?;
                                                        ops::i32_store(vm, 0, l1232, 16u32, l1219)?;
                                                        ops::i32_store(vm, 0, l1232, 20u32, l1221)?;
                                                        ops::i32_store(vm, 0, l1232, 24u32, l1223)?;
                                                        ops::i32_store(vm, 0, l1232, 28u32, l1225)?;
                                                        ops::i32_store(vm, 0, l1232, 32u32, l1227)?;
                                                        ops::i32_store(vm, 0, l1232, 36u32, l1229)?;
                                                        ops::i32_store(vm, 0, l1232, 40u32, l1231)?;
                                                        l1233 = l1232;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1234 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l1234, 0u32, l1205)?;
                                                        ops::i32_store(vm, 0, l1234, 4u32, l1233)?;
                                                        s_i32_0 = l1234;
                                                    }
                                                }
                                                l1235 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1235, 0u32)?;
                                                'blk_270: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l1235, 4u32)?;
                                                        l1236 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1030, l1236, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l1198 = ops::i32_add(l1198, 1i32);
                                            continue 'blk_267;
                                            break 'blk_267;
                                        }
                                    }
                                } else {
                                    'blk_271: {
                                        if ops::i64_eq(l1151, -1i64) != 0 {
                                            'blk_272: {
                                                if ops::i64_ne(l1152, -1i64) != 0 {
                                                    s_i64_0 = l1152;
                                                } else {
                                                    s_i64_0 = l1031;
                                                }
                                            }
                                            l1151 = s_i64_0;
                                        } else {
                                        }
                                    }
                                    l1237 = l964;
                                    l1238 = l1151;
                                    s_i32_1 = ops::i32_load(vm, 0, l1237, 4u32)?;
                                    'blk_273: {
                                        if ops::i64_lt_u(l1238, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1239 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1237, l1238, host)?;
                                            l1240 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1241 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1241, 0u32, l1239)?;
                                            ops::i32_store(vm, 0, l1241, 4u32, l1240)?;
                                            s_i32_0 = l1241;
                                        } else {
                                            l1242 = 0i32;
                                            l1243 = 0i32;
                                            l1244 = 0i32;
                                            l1245 = 0i32;
                                            l1246 = 0i32;
                                            l1247 = 0i32;
                                            l1248 = 0i32;
                                            l1249 = 0i64;
                                            l1250 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1251 = s_i32_0;
                                            ops::i64_store(vm, 0, l1251, 0u32, l1249)?;
                                            ops::i64_store(vm, 0, l1251, 8u32, l1250)?;
                                            l1252 = l1251;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1253 = s_i32_0;
                                            ops::i32_store(vm, 0, l1253, 0u32, ops::i32_add(l1253, 16i32))?;
                                            ops::i32_store(vm, 0, l1253, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1253, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1253, 12u32, 1i32)?;
                                            l1254 = l1253;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1255 = s_i32_0;
                                            ops::i32_store(vm, 0, l1255, 0u32, ops::i32_add(l1255, 16i32))?;
                                            ops::i32_store(vm, 0, l1255, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1255, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1255, 12u32, 1i32)?;
                                            l1256 = l1255;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1257 = s_i32_0;
                                            ops::i32_store(vm, 0, l1257, 0u32, ops::i32_add(l1257, 16i32))?;
                                            ops::i32_store(vm, 0, l1257, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1257, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1257, 12u32, 1i32)?;
                                            l1258 = l1257;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1259 = s_i32_0;
                                            ops::i32_store(vm, 0, l1259, 0u32, ops::i32_add(l1259, 16i32))?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1259, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1259, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1259, 12u32, 1i32)?;
                                            l1260 = l1259;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1261 = s_i32_0;
                                            ops::i32_store(vm, 0, l1261, 0u32, ops::i32_add(l1261, 16i32))?;
                                            ops::i32_store(vm, 0, l1261, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1261, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1261, 12u32, 1i32)?;
                                            l1262 = l1261;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1263 = s_i32_0;
                                            ops::i32_store(vm, 0, l1263, 0u32, ops::i32_add(l1263, 16i32))?;
                                            ops::i32_store(vm, 0, l1263, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1263, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1263, 12u32, 1i32)?;
                                            l1264 = l1263;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1265 = s_i32_0;
                                            ops::i32_store(vm, 0, l1265, 0u32, ops::i32_add(l1265, 16i32))?;
                                            ops::i32_store(vm, 0, l1265, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1265, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1265, 12u32, 1i32)?;
                                            l1266 = l1265;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1267 = s_i32_0;
                                            ops::i32_store(vm, 0, l1267, 0u32, ops::i32_add(l1267, 16i32))?;
                                            ops::i32_store(vm, 0, l1267, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1267, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1267, 12u32, 1i32)?;
                                            l1268 = l1267;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1269 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1269, 0u32, l1243)?;
                                            ops::i32_store8(vm, 0, l1269, 1u32, l1244)?;
                                            ops::i32_store8(vm, 0, l1269, 2u32, l1245)?;
                                            ops::i32_store8(vm, 0, l1269, 3u32, l1246)?;
                                            ops::i32_store8(vm, 0, l1269, 4u32, l1247)?;
                                            ops::i32_store8(vm, 0, l1269, 5u32, l1248)?;
                                            ops::i32_store(vm, 0, l1269, 8u32, l1252)?;
                                            ops::i32_store(vm, 0, l1269, 12u32, l1254)?;
                                            ops::i32_store(vm, 0, l1269, 16u32, l1256)?;
                                            ops::i32_store(vm, 0, l1269, 20u32, l1258)?;
                                            ops::i32_store(vm, 0, l1269, 24u32, l1260)?;
                                            ops::i32_store(vm, 0, l1269, 28u32, l1262)?;
                                            ops::i32_store(vm, 0, l1269, 32u32, l1264)?;
                                            ops::i32_store(vm, 0, l1269, 36u32, l1266)?;
                                            ops::i32_store(vm, 0, l1269, 40u32, l1268)?;
                                            l1270 = l1269;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1271 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1271, 0u32, l1242)?;
                                            ops::i32_store(vm, 0, l1271, 4u32, l1270)?;
                                            s_i32_0 = l1271;
                                        }
                                    }
                                    l1272 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1272, 0u32)?;
                                    'blk_274: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1272, 4u32)?;
                                            l1273 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l1112, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                            l1274 = s_i32_0;
                                            l1275 = l1112;
                                            s_i32_0 = ops::i32_load(vm, 0, l1275, 0u32)?;
                                            l1276 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l1275, 4u32)?;
                                            l1277 = s_i32_0;
                                            l1278 = 0i32;
                                            'blk_275: {
                                                'blk_276: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l1278, l1277) != 0 {
                                                        break 'blk_275;
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1276, ops::i32_mul(l1278, 8i32)), 0u32)?;
                                                    l1279 = s_i64_0;
                                                    'blk_277: {
                                                        'blk_278: {
                                                            if ops::i64_ne(l1279, l1151) != 0 {
                                                                l1280 = l964;
                                                                l1281 = l1279;
                                                                s_i32_1 = ops::i32_load(vm, 0, l1280, 4u32)?;
                                                                'blk_279: {
                                                                    if ops::i64_lt_u(l1281, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        l1282 = 1i32;
                                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1280, l1281, host)?;
                                                                        l1283 = s_i32_0;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1284 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1284, 0u32, l1282)?;
                                                                        ops::i32_store(vm, 0, l1284, 4u32, l1283)?;
                                                                        s_i32_0 = l1284;
                                                                    } else {
                                                                        l1285 = 0i32;
                                                                        l1286 = 0i32;
                                                                        l1287 = 0i32;
                                                                        l1288 = 0i32;
                                                                        l1289 = 0i32;
                                                                        l1290 = 0i32;
                                                                        l1291 = 0i32;
                                                                        l1292 = 0i64;
                                                                        l1293 = 0i64;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1294 = s_i32_0;
                                                                        ops::i64_store(vm, 0, l1294, 0u32, l1292)?;
                                                                        ops::i64_store(vm, 0, l1294, 8u32, l1293)?;
                                                                        l1295 = l1294;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1296 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1296, 0u32, ops::i32_add(l1296, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1296, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1296, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1296, 12u32, 1i32)?;
                                                                        l1297 = l1296;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1298 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1298, 0u32, ops::i32_add(l1298, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1298, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1298, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1298, 12u32, 1i32)?;
                                                                        l1299 = l1298;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1300 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1300, 0u32, ops::i32_add(l1300, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1300, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1300, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1300, 12u32, 1i32)?;
                                                                        l1301 = l1300;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1302 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1302, 0u32, ops::i32_add(l1302, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1302, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1302, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1302, 12u32, 1i32)?;
                                                                        l1303 = l1302;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1304 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1304, 0u32, ops::i32_add(l1304, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1304, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1304, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1304, 12u32, 1i32)?;
                                                                        l1305 = l1304;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1306 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1306, 0u32, ops::i32_add(l1306, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1306, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1306, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1306, 12u32, 1i32)?;
                                                                        l1307 = l1306;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1308 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1308, 0u32, ops::i32_add(l1308, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1308, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1308, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1308, 12u32, 1i32)?;
                                                                        l1309 = l1308;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1310 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1310, 0u32, ops::i32_add(l1310, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1310, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1310, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1310, 12u32, 1i32)?;
                                                                        l1311 = l1310;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                                        l1312 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1312, 0u32, l1286)?;
                                                                        ops::i32_store8(vm, 0, l1312, 1u32, l1287)?;
                                                                        ops::i32_store8(vm, 0, l1312, 2u32, l1288)?;
                                                                        ops::i32_store8(vm, 0, l1312, 3u32, l1289)?;
                                                                        ops::i32_store8(vm, 0, l1312, 4u32, l1290)?;
                                                                        ops::i32_store8(vm, 0, l1312, 5u32, l1291)?;
                                                                        ops::i32_store(vm, 0, l1312, 8u32, l1295)?;
                                                                        ops::i32_store(vm, 0, l1312, 12u32, l1297)?;
                                                                        ops::i32_store(vm, 0, l1312, 16u32, l1299)?;
                                                                        ops::i32_store(vm, 0, l1312, 20u32, l1301)?;
                                                                        ops::i32_store(vm, 0, l1312, 24u32, l1303)?;
                                                                        ops::i32_store(vm, 0, l1312, 28u32, l1305)?;
                                                                        ops::i32_store(vm, 0, l1312, 32u32, l1307)?;
                                                                        ops::i32_store(vm, 0, l1312, 36u32, l1309)?;
                                                                        ops::i32_store(vm, 0, l1312, 40u32, l1311)?;
                                                                        vm.deduct_1(host)?;
                                                                        l1313 = l1312;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1314 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1314, 0u32, l1285)?;
                                                                        ops::i32_store(vm, 0, l1314, 4u32, l1313)?;
                                                                        s_i32_0 = l1314;
                                                                    }
                                                                }
                                                                l1315 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1315, 0u32)?;
                                                                'blk_280: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l1315, 4u32)?;
                                                                        l1316 = s_i32_0;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1274, l1316, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l1278 = ops::i32_add(l1278, 1i32);
                                                    continue 'blk_276;
                                                    break 'blk_276;
                                                }
                                            }
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1274, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 38usize, l1273, s_i32_2, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1030, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l1031 = ops::i64_add(l1031, 1i64);
            continue 'blk_232;
            break 'blk_232;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1030, host)?;
    l1317 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l1319 = s_i32_0;
    ops::i32_store(vm, 0, l1319, 0u32, ops::i32_add(l1319, 16i32))?;
    ops::i32_store(vm, 0, l1319, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1319, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1319, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1319, 64i64, host)?;
    l1318 = s_i32_0;
    l1320 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l1320, 0u32)?;
    l1321 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1320, 4u32)?;
    l1322 = s_i32_0;
    l1323 = 0i32;
    'blk_281: {
        'blk_282: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1323, l1322) != 0 {
                break 'blk_281;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1321, ops::i32_mul(l1323, 4i32)), 0u32)?;
            l1324 = s_i32_0;
            'blk_283: {
                s_i32_0 = ops::i32_load(vm, 0, l1324, 28u32)?;
                l1325 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1325, 4u32)?;
                'blk_284: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l1327 = s_i32_0;
                        ops::i32_store(vm, 0, l1327, 0u32, ops::i32_add(l1327, 16i32))?;
                        ops::i32_store(vm, 0, l1327, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l1327, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l1327, 12u32, 1i32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1327, 64i64, host)?;
                        l1326 = s_i32_0;
                        l1328 = l1325;
                        s_i32_0 = ops::i32_load(vm, 0, l1328, 0u32)?;
                        l1329 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1328, 4u32)?;
                        l1330 = s_i32_0;
                        l1331 = 0i32;
                        'blk_285: {
                            'blk_286: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1331, l1330) != 0 {
                                    break 'blk_285;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1329, ops::i32_mul(l1331, 4i32)), 0u32)?;
                                l1332 = s_i32_0;
                                'blk_287: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1332, host)?;
                                    l1333 = s_i64_0;
                                    l1334 = l1333;
                                    s_i32_1 = ops::i32_load(vm, 0, l1326, 4u32)?;
                                    'blk_288: {
                                        if ops::i64_lt_u(l1334, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1335 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1326, l1334, host)?;
                                            l1336 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1337 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1337, 0u32, l1335)?;
                                            ops::i32_store(vm, 0, l1337, 4u32, l1336)?;
                                            s_i32_0 = l1337;
                                        } else {
                                            l1338 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1339 = s_i32_0;
                                            ops::i32_store(vm, 0, l1339, 0u32, ops::i32_add(l1339, 16i32))?;
                                            ops::i32_store(vm, 0, l1339, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1339, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1339, 12u32, 1i32)?;
                                            l1340 = l1339;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1341 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1341, 0u32, l1338)?;
                                            ops::i32_store(vm, 0, l1341, 4u32, l1340)?;
                                            s_i32_0 = l1341;
                                        }
                                    }
                                    l1342 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1342, 0u32)?;
                                    'blk_289: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1342, 4u32)?;
                                            l1343 = s_i32_0;
                                            s_i32_0 = l1343;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1344 = s_i32_0;
                                            ops::i32_store(vm, 0, l1344, 0u32, ops::i32_add(l1344, 16i32))?;
                                            ops::i32_store(vm, 0, l1344, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1344, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1344, 12u32, 1i32)?;
                                            s_i32_0 = l1344;
                                        }
                                    }
                                    l1345 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1345, l1332, host)?;
                                    'blk_290: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1345, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                            l1346 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1346, l1345, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1346, l1332, host)?;
                                            l1347 = l1333;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1346, host)?;
                                            l1348 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l1326, 4u32)?;
                                            'blk_291: {
                                                if ops::i64_lt_u(l1347, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1326, l1347, l1348, host)?;
                                                    l1349 = 1i32;
                                                    l1350 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1351 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1351, 0u32, l1349)?;
                                                    ops::i32_store8(vm, 0, l1351, 1u32, l1350)?;
                                                    s_i32_0 = l1351;
                                                } else {
                                                    l1352 = 0i32;
                                                    l1353 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1354 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1354, 0u32, l1352)?;
                                                    ops::i32_store8(vm, 0, l1354, 1u32, l1353)?;
                                                    s_i32_0 = l1354;
                                                }
                                            }
                                            l1355 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1355, 0u32)?;
                                            'blk_292: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1355, 1u32)?;
                                                    l1356 = s_i32_0;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1331 = ops::i32_add(l1331, 1i32);
                                continue 'blk_286;
                                break 'blk_286;
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l1324, 32u32)?;
                        l1357 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1357, 0u32)?;
                        l1358 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1357, 4u32)?;
                        l1359 = s_i32_0;
                        l1360 = 0i32;
                        'blk_293: {
                            'blk_294: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1360, l1359) != 0 {
                                    break 'blk_293;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1358, ops::i32_mul(l1360, 4i32)), 0u32)?;
                                l1361 = s_i32_0;
                                'blk_295: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1361, host)?;
                                    l1362 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l1326, 4u32)?;
                                    'blk_296: {
                                        if ops::i64_lt_u(l1362, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1363 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1326, l1362, host)?;
                                            l1364 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1365 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1365, 0u32, l1363)?;
                                            ops::i32_store(vm, 0, l1365, 4u32, l1364)?;
                                            s_i32_0 = l1365;
                                        } else {
                                            l1366 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1367 = s_i32_0;
                                            ops::i32_store(vm, 0, l1367, 0u32, ops::i32_add(l1367, 16i32))?;
                                            ops::i32_store(vm, 0, l1367, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1367, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1367, 12u32, 1i32)?;
                                            l1368 = l1367;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1369 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1369, 0u32, l1366)?;
                                            ops::i32_store(vm, 0, l1369, 4u32, l1368)?;
                                            s_i32_0 = l1369;
                                        }
                                    }
                                    l1370 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1370, 0u32)?;
                                    'blk_297: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1370, 4u32)?;
                                            l1371 = s_i32_0;
                                            s_i32_0 = l1371;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1372 = s_i32_0;
                                            ops::i32_store(vm, 0, l1372, 0u32, ops::i32_add(l1372, 16i32))?;
                                            ops::i32_store(vm, 0, l1372, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1372, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1372, 12u32, 1i32)?;
                                            s_i32_0 = l1372;
                                        }
                                    }
                                    l1373 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1373, l1361, host)?;
                                    'blk_298: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1361, host)?;
                                            l1374 = s_i64_0;
                                            l1375 = l1374;
                                            s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                            'blk_299: {
                                                if ops::i64_lt_u(l1375, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1376 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1318, l1375, host)?;
                                                    l1377 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1378 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1378, 0u32, l1376)?;
                                                    ops::i32_store(vm, 0, l1378, 4u32, l1377)?;
                                                    s_i32_0 = l1378;
                                                } else {
                                                    l1379 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1380 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1380, 0u32, ops::i32_add(l1380, 16i32))?;
                                                    ops::i32_store(vm, 0, l1380, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1380, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1380, 12u32, 1i32)?;
                                                    l1381 = l1380;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1382 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1382, 0u32, l1379)?;
                                                    ops::i32_store(vm, 0, l1382, 4u32, l1381)?;
                                                    s_i32_0 = l1382;
                                                }
                                            }
                                            l1383 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1383, 0u32)?;
                                            'blk_300: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1383, 4u32)?;
                                                    l1384 = s_i32_0;
                                                    s_i32_0 = l1384;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1385 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1385, 0u32, ops::i32_add(l1385, 16i32))?;
                                                    ops::i32_store(vm, 0, l1385, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1385, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1385, 12u32, 1i32)?;
                                                    s_i32_0 = l1385;
                                                }
                                            }
                                            l1386 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1386, l1361, host)?;
                                            'blk_301: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1386, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1387 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1387, l1386, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1387, l1361, host)?;
                                                    l1388 = l1374;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1387, host)?;
                                                    l1389 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                                    'blk_302: {
                                                        if ops::i64_lt_u(l1388, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1318, l1388, l1389, host)?;
                                                            l1390 = 1i32;
                                                            l1391 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1392 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1392, 0u32, l1390)?;
                                                            ops::i32_store8(vm, 0, l1392, 1u32, l1391)?;
                                                            s_i32_0 = l1392;
                                                        } else {
                                                            l1393 = 0i32;
                                                            l1394 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1395 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1395, 0u32, l1393)?;
                                                            ops::i32_store8(vm, 0, l1395, 1u32, l1394)?;
                                                            s_i32_0 = l1395;
                                                        }
                                                    }
                                                    l1396 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1396, 0u32)?;
                                                    'blk_303: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1396, 1u32)?;
                                                            l1397 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1360 = ops::i32_add(l1360, 1i32);
                                continue 'blk_294;
                                break 'blk_294;
                            }
                        }
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l1324, 32u32)?;
                        l1398 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1398, 0u32)?;
                        l1399 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1398, 4u32)?;
                        l1400 = s_i32_0;
                        l1401 = 0i32;
                        'blk_304: {
                            'blk_305: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1401, l1400) != 0 {
                                    break 'blk_304;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1399, ops::i32_mul(l1401, 4i32)), 0u32)?;
                                l1402 = s_i32_0;
                                'blk_306: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1325, l1402, host)?;
                                    'blk_307: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1402, host)?;
                                            l1403 = s_i64_0;
                                            l1404 = l1403;
                                            s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                            'blk_308: {
                                                if ops::i64_lt_u(l1404, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1405 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1318, l1404, host)?;
                                                    l1406 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1407 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1407, 0u32, l1405)?;
                                                    ops::i32_store(vm, 0, l1407, 4u32, l1406)?;
                                                    s_i32_0 = l1407;
                                                } else {
                                                    l1408 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1409 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1409, 0u32, ops::i32_add(l1409, 16i32))?;
                                                    ops::i32_store(vm, 0, l1409, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1409, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1409, 12u32, 1i32)?;
                                                    l1410 = l1409;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1411 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1411, 0u32, l1408)?;
                                                    ops::i32_store(vm, 0, l1411, 4u32, l1410)?;
                                                    s_i32_0 = l1411;
                                                }
                                            }
                                            l1412 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1412, 0u32)?;
                                            'blk_309: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1412, 4u32)?;
                                                    l1413 = s_i32_0;
                                                    s_i32_0 = l1413;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1414 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1414, 0u32, ops::i32_add(l1414, 16i32))?;
                                                    ops::i32_store(vm, 0, l1414, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1414, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1414, 12u32, 1i32)?;
                                                    s_i32_0 = l1414;
                                                }
                                            }
                                            l1415 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1415, l1402, host)?;
                                            'blk_310: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1415, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1416 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1416, l1415, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1416, l1402, host)?;
                                                    l1417 = l1403;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1416, host)?;
                                                    l1418 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                                    'blk_311: {
                                                        if ops::i64_lt_u(l1417, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1318, l1417, l1418, host)?;
                                                            l1419 = 1i32;
                                                            l1420 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1421 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1421, 0u32, l1419)?;
                                                            ops::i32_store8(vm, 0, l1421, 1u32, l1420)?;
                                                            s_i32_0 = l1421;
                                                        } else {
                                                            l1422 = 0i32;
                                                            l1423 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1424 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1424, 0u32, l1422)?;
                                                            ops::i32_store8(vm, 0, l1424, 1u32, l1423)?;
                                                            s_i32_0 = l1424;
                                                        }
                                                    }
                                                    l1425 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1425, 0u32)?;
                                                    'blk_312: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1425, 1u32)?;
                                                            l1426 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1401 = ops::i32_add(l1401, 1i32);
                                continue 'blk_305;
                                break 'blk_305;
                            }
                        }
                    }
                }
            }
            l1323 = ops::i32_add(l1323, 1i32);
            continue 'blk_282;
            break 'blk_282;
        }
    }
    l1427 = l1317;
    s_i32_0 = ops::i32_load(vm, 0, l1427, 0u32)?;
    l1428 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1427, 4u32)?;
    l1429 = s_i32_0;
    l1430 = 0i32;
    'blk_313: {
        'blk_314: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1430, l1429) != 0 {
                break 'blk_313;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1428, ops::i32_mul(l1430, 4i32)), 0u32)?;
            l1431 = s_i32_0;
            'blk_315: {
                s_i32_0 = ops::i32_load(vm, 0, l1431, 28u32)?;
                l1432 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1432, 4u32)?;
                'blk_316: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l1434 = s_i32_0;
                        ops::i32_store(vm, 0, l1434, 0u32, ops::i32_add(l1434, 16i32))?;
                        ops::i32_store(vm, 0, l1434, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l1434, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l1434, 12u32, 1i32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1434, 64i64, host)?;
                        l1433 = s_i32_0;
                        l1435 = l1432;
                        s_i32_0 = ops::i32_load(vm, 0, l1435, 0u32)?;
                        l1436 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1435, 4u32)?;
                        l1437 = s_i32_0;
                        l1438 = 0i32;
                        'blk_317: {
                            'blk_318: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1438, l1437) != 0 {
                                    break 'blk_317;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1436, ops::i32_mul(l1438, 4i32)), 0u32)?;
                                l1439 = s_i32_0;
                                'blk_319: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1439, host)?;
                                    l1440 = s_i64_0;
                                    l1441 = l1440;
                                    s_i32_1 = ops::i32_load(vm, 0, l1433, 4u32)?;
                                    'blk_320: {
                                        if ops::i64_lt_u(l1441, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1442 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1433, l1441, host)?;
                                            l1443 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1444 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1444, 0u32, l1442)?;
                                            ops::i32_store(vm, 0, l1444, 4u32, l1443)?;
                                            s_i32_0 = l1444;
                                        } else {
                                            l1445 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1446 = s_i32_0;
                                            ops::i32_store(vm, 0, l1446, 0u32, ops::i32_add(l1446, 16i32))?;
                                            ops::i32_store(vm, 0, l1446, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1446, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1446, 12u32, 1i32)?;
                                            l1447 = l1446;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1448 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1448, 0u32, l1445)?;
                                            ops::i32_store(vm, 0, l1448, 4u32, l1447)?;
                                            s_i32_0 = l1448;
                                        }
                                    }
                                    l1449 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1449, 0u32)?;
                                    'blk_321: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1449, 4u32)?;
                                            l1450 = s_i32_0;
                                            s_i32_0 = l1450;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1451 = s_i32_0;
                                            ops::i32_store(vm, 0, l1451, 0u32, ops::i32_add(l1451, 16i32))?;
                                            ops::i32_store(vm, 0, l1451, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1451, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1451, 12u32, 1i32)?;
                                            s_i32_0 = l1451;
                                        }
                                    }
                                    l1452 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1452, l1439, host)?;
                                    'blk_322: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1452, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                            l1453 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1453, l1452, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1453, l1439, host)?;
                                            l1454 = l1440;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1453, host)?;
                                            l1455 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l1433, 4u32)?;
                                            'blk_323: {
                                                if ops::i64_lt_u(l1454, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1433, l1454, l1455, host)?;
                                                    l1456 = 1i32;
                                                    l1457 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1458 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1458, 0u32, l1456)?;
                                                    ops::i32_store8(vm, 0, l1458, 1u32, l1457)?;
                                                    s_i32_0 = l1458;
                                                } else {
                                                    l1459 = 0i32;
                                                    l1460 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1461 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1461, 0u32, l1459)?;
                                                    ops::i32_store8(vm, 0, l1461, 1u32, l1460)?;
                                                    s_i32_0 = l1461;
                                                }
                                            }
                                            l1462 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1462, 0u32)?;
                                            'blk_324: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1462, 1u32)?;
                                                    l1463 = s_i32_0;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1438 = ops::i32_add(l1438, 1i32);
                                continue 'blk_318;
                                break 'blk_318;
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l1431, 32u32)?;
                        l1464 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1464, 0u32)?;
                        l1465 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1464, 4u32)?;
                        l1466 = s_i32_0;
                        l1467 = 0i32;
                        'blk_325: {
                            'blk_326: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1467, l1466) != 0 {
                                    break 'blk_325;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1465, ops::i32_mul(l1467, 4i32)), 0u32)?;
                                l1468 = s_i32_0;
                                'blk_327: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1468, host)?;
                                    l1469 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l1433, 4u32)?;
                                    'blk_328: {
                                        if ops::i64_lt_u(l1469, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1470 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1433, l1469, host)?;
                                            l1471 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1472 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1472, 0u32, l1470)?;
                                            ops::i32_store(vm, 0, l1472, 4u32, l1471)?;
                                            s_i32_0 = l1472;
                                        } else {
                                            l1473 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1474 = s_i32_0;
                                            ops::i32_store(vm, 0, l1474, 0u32, ops::i32_add(l1474, 16i32))?;
                                            ops::i32_store(vm, 0, l1474, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1474, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1474, 12u32, 1i32)?;
                                            l1475 = l1474;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1476 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1476, 0u32, l1473)?;
                                            ops::i32_store(vm, 0, l1476, 4u32, l1475)?;
                                            s_i32_0 = l1476;
                                        }
                                    }
                                    l1477 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1477, 0u32)?;
                                    'blk_329: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1477, 4u32)?;
                                            l1478 = s_i32_0;
                                            s_i32_0 = l1478;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1479 = s_i32_0;
                                            ops::i32_store(vm, 0, l1479, 0u32, ops::i32_add(l1479, 16i32))?;
                                            ops::i32_store(vm, 0, l1479, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1479, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1479, 12u32, 1i32)?;
                                            s_i32_0 = l1479;
                                        }
                                    }
                                    l1480 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1480, l1468, host)?;
                                    'blk_330: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1468, host)?;
                                            l1481 = s_i64_0;
                                            l1482 = l1481;
                                            s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                            'blk_331: {
                                                if ops::i64_lt_u(l1482, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1483 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1318, l1482, host)?;
                                                    l1484 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1485 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1485, 0u32, l1483)?;
                                                    ops::i32_store(vm, 0, l1485, 4u32, l1484)?;
                                                    s_i32_0 = l1485;
                                                } else {
                                                    l1486 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1487 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1487, 0u32, ops::i32_add(l1487, 16i32))?;
                                                    ops::i32_store(vm, 0, l1487, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1487, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1487, 12u32, 1i32)?;
                                                    l1488 = l1487;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1489 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1489, 0u32, l1486)?;
                                                    ops::i32_store(vm, 0, l1489, 4u32, l1488)?;
                                                    s_i32_0 = l1489;
                                                }
                                            }
                                            l1490 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1490, 0u32)?;
                                            'blk_332: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1490, 4u32)?;
                                                    l1491 = s_i32_0;
                                                    s_i32_0 = l1491;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1492 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1492, 0u32, ops::i32_add(l1492, 16i32))?;
                                                    ops::i32_store(vm, 0, l1492, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1492, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1492, 12u32, 1i32)?;
                                                    s_i32_0 = l1492;
                                                }
                                            }
                                            l1493 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1493, l1468, host)?;
                                            'blk_333: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1493, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1494 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1494, l1493, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1494, l1468, host)?;
                                                    l1495 = l1481;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1494, host)?;
                                                    l1496 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                                    'blk_334: {
                                                        if ops::i64_lt_u(l1495, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1318, l1495, l1496, host)?;
                                                            l1497 = 1i32;
                                                            l1498 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1499 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1499, 0u32, l1497)?;
                                                            ops::i32_store8(vm, 0, l1499, 1u32, l1498)?;
                                                            s_i32_0 = l1499;
                                                        } else {
                                                            l1500 = 0i32;
                                                            l1501 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1502 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1502, 0u32, l1500)?;
                                                            ops::i32_store8(vm, 0, l1502, 1u32, l1501)?;
                                                            s_i32_0 = l1502;
                                                        }
                                                    }
                                                    l1503 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1503, 0u32)?;
                                                    'blk_335: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1503, 1u32)?;
                                                            l1504 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1467 = ops::i32_add(l1467, 1i32);
                                continue 'blk_326;
                                break 'blk_326;
                            }
                        }
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l1431, 32u32)?;
                        l1505 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1505, 0u32)?;
                        l1506 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1505, 4u32)?;
                        l1507 = s_i32_0;
                        l1508 = 0i32;
                        'blk_336: {
                            'blk_337: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1508, l1507) != 0 {
                                    break 'blk_336;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1506, ops::i32_mul(l1508, 4i32)), 0u32)?;
                                l1509 = s_i32_0;
                                'blk_338: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1432, l1509, host)?;
                                    'blk_339: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1509, host)?;
                                            l1510 = s_i64_0;
                                            l1511 = l1510;
                                            s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                            'blk_340: {
                                                if ops::i64_lt_u(l1511, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1512 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1318, l1511, host)?;
                                                    l1513 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1514 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1514, 0u32, l1512)?;
                                                    ops::i32_store(vm, 0, l1514, 4u32, l1513)?;
                                                    s_i32_0 = l1514;
                                                } else {
                                                    l1515 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1516 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1516, 0u32, ops::i32_add(l1516, 16i32))?;
                                                    ops::i32_store(vm, 0, l1516, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1516, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1516, 12u32, 1i32)?;
                                                    l1517 = l1516;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1518 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1518, 0u32, l1515)?;
                                                    ops::i32_store(vm, 0, l1518, 4u32, l1517)?;
                                                    s_i32_0 = l1518;
                                                }
                                            }
                                            l1519 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1519, 0u32)?;
                                            'blk_341: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1519, 4u32)?;
                                                    l1520 = s_i32_0;
                                                    s_i32_0 = l1520;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1521 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1521, 0u32, ops::i32_add(l1521, 16i32))?;
                                                    ops::i32_store(vm, 0, l1521, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1521, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1521, 12u32, 1i32)?;
                                                    s_i32_0 = l1521;
                                                }
                                            }
                                            l1522 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1522, l1509, host)?;
                                            'blk_342: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1522, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1523 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1523, l1522, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1523, l1509, host)?;
                                                    l1524 = l1510;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1523, host)?;
                                                    l1525 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1318, 4u32)?;
                                                    'blk_343: {
                                                        if ops::i64_lt_u(l1524, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1318, l1524, l1525, host)?;
                                                            l1526 = 1i32;
                                                            l1527 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1528 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1528, 0u32, l1526)?;
                                                            ops::i32_store8(vm, 0, l1528, 1u32, l1527)?;
                                                            s_i32_0 = l1528;
                                                        } else {
                                                            l1529 = 0i32;
                                                            l1530 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1531 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1531, 0u32, l1529)?;
                                                            ops::i32_store8(vm, 0, l1531, 1u32, l1530)?;
                                                            s_i32_0 = l1531;
                                                        }
                                                    }
                                                    l1532 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1532, 0u32)?;
                                                    'blk_344: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1532, 1u32)?;
                                                            l1533 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1508 = ops::i32_add(l1508, 1i32);
                                continue 'blk_337;
                                break 'blk_337;
                            }
                        }
                    }
                }
            }
            l1430 = ops::i32_add(l1430, 1i32);
            continue 'blk_314;
            break 'blk_314;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1318, host)?;
    l1534 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1317, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l1535 = s_i32_0;
    l1536 = l1317;
    s_i32_0 = ops::i32_load(vm, 0, l1536, 0u32)?;
    l1537 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1536, 4u32)?;
    l1538 = s_i32_0;
    l1539 = 0i32;
    'blk_345: {
        'blk_346: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1539, l1538) != 0 {
                break 'blk_345;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1537, ops::i32_mul(l1539, 4i32)), 0u32)?;
            l1540 = s_i32_0;
            'blk_347: {
                s_i32_0 = ops::i32_load(vm, 0, l1540, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l1540, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 40usize, s_i32_0, s_i32_1, host)?;
                l1541 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1540, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 41usize, s_i32_0, l1534, host)?;
                l1542 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l1540, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l1540, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 42usize, s_i32_0, 1i32, s_i32_2, l1541, l1542, host)?;
                l1543 = s_i32_0;
                l1544 = l1540;
                l1545 = l1541;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1546 = s_i32_1;
                vm.memory_copy(0, 0, l1546, l1544, 44i32, host)?;
                ops::i32_store(vm, 0, l1546, 24u32, l1545)?;
                l1547 = l1546;
                l1548 = l1543;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1549 = s_i32_1;
                vm.memory_copy(0, 0, l1549, l1547, 44i32, host)?;
                ops::i32_store(vm, 0, l1549, 40u32, l1548)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1535, l1549, host)?;
            }
            l1539 = ops::i32_add(l1539, 1i32);
            continue 'blk_346;
            break 'blk_346;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1535, host)?;
    l1550 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1550, 4u32)?;
    l1551 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 26usize, l1550, host)?;
    l1552 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 27usize, 0i32, l1551, host)?;
    l1553 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l1554 = s_i32_0;
    l1555 = 0i64;
    'blk_348: {
        'blk_349: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l1555, l1551)) != 0 {
                break 'blk_348;
            }
            l1556 = -1i64;
            l1557 = 0i64;
            'blk_350: {
                'blk_351: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l1557, l1551)) != 0 {
                        break 'blk_350;
                    }
                    l1558 = l1557;
                    s_i32_1 = ops::i32_load(vm, 0, l1553, 4u32)?;
                    'blk_352: {
                        if ops::i64_lt_u(l1558, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1559 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1553, l1558, host)?;
                            l1560 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1561 = s_i32_0;
                            ops::i32_store8(vm, 0, l1561, 0u32, l1559)?;
                            ops::i32_store8(vm, 0, l1561, 1u32, l1560)?;
                            s_i32_0 = l1561;
                        } else {
                            l1562 = 0i32;
                            l1563 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1564 = s_i32_0;
                            ops::i32_store8(vm, 0, l1564, 0u32, l1562)?;
                            ops::i32_store8(vm, 0, l1564, 1u32, l1563)?;
                            s_i32_0 = l1564;
                        }
                    }
                    l1565 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1565, 0u32)?;
                    'blk_353: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1565, 1u32)?;
                            l1566 = s_i32_0;
                            s_i32_0 = l1566;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l1567 = s_i32_0;
                    'blk_354: {
                        if ops::i32_eqz(l1567) != 0 {
                            l1568 = 1i32;
                            l1569 = l1552;
                            l1570 = l1557;
                            s_i32_1 = ops::i32_load(vm, 0, l1569, 4u32)?;
                            'blk_355: {
                                if ops::i64_lt_u(l1570, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1571 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1569, l1570, host)?;
                                    l1572 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1573 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1573, 0u32, l1571)?;
                                    ops::i32_store(vm, 0, l1573, 4u32, l1572)?;
                                    s_i32_0 = l1573;
                                } else {
                                    l1574 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1575 = s_i32_0;
                                    ops::i32_store(vm, 0, l1575, 0u32, ops::i32_add(l1575, 16i32))?;
                                    ops::i32_store(vm, 0, l1575, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1575, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1575, 12u32, 1i32)?;
                                    l1576 = l1575;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1577 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1577, 0u32, l1574)?;
                                    ops::i32_store(vm, 0, l1577, 4u32, l1576)?;
                                    s_i32_0 = l1577;
                                }
                            }
                            l1578 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1578, 0u32)?;
                            'blk_356: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1578, 4u32)?;
                                    l1579 = s_i32_0;
                                    l1580 = l1579;
                                    s_i32_0 = ops::i32_load(vm, 0, l1580, 0u32)?;
                                    l1581 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1580, 4u32)?;
                                    l1582 = s_i32_0;
                                    l1583 = 0i32;
                                    'blk_357: {
                                        'blk_358: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l1583, l1582) != 0 {
                                                break 'blk_357;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1581, ops::i32_mul(l1583, 8i32)), 0u32)?;
                                            l1584 = s_i64_0;
                                            'blk_359: {
                                                l1585 = l1584;
                                                s_i32_1 = ops::i32_load(vm, 0, l1553, 4u32)?;
                                                'blk_360: {
                                                    if ops::i64_lt_u(l1585, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l1586 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1553, l1585, host)?;
                                                        l1587 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1588 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1588, 0u32, l1586)?;
                                                        ops::i32_store8(vm, 0, l1588, 1u32, l1587)?;
                                                        s_i32_0 = l1588;
                                                    } else {
                                                        l1589 = 0i32;
                                                        l1590 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1591 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1591, 0u32, l1589)?;
                                                        ops::i32_store8(vm, 0, l1591, 1u32, l1590)?;
                                                        s_i32_0 = l1591;
                                                    }
                                                }
                                                l1592 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1592, 0u32)?;
                                                'blk_361: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1592, 1u32)?;
                                                        l1593 = s_i32_0;
                                                        s_i32_0 = l1593;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l1594 = s_i32_0;
                                                'blk_362: {
                                                    if ops::i32_eqz(l1594) != 0 {
                                                        l1568 = 0i32;
                                                        break 'blk_357;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l1583 = ops::i32_add(l1583, 1i32);
                                            continue 'blk_358;
                                            break 'blk_358;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_363: {
                                if l1568 != 0 {
                                    l1556 = l1557;
                                    break 'blk_350;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l1557 = ops::i64_add(l1557, 1i64);
                    continue 'blk_351;
                    break 'blk_351;
                }
            }
            'blk_364: {
                if ops::i64_eq(l1556, -1i64) != 0 {
                    l1595 = 0i64;
                    'blk_365: {
                        'blk_366: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l1595, l1551)) != 0 {
                                break 'blk_365;
                            }
                            l1596 = l1595;
                            s_i32_1 = ops::i32_load(vm, 0, l1553, 4u32)?;
                            'blk_367: {
                                if ops::i64_lt_u(l1596, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1597 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1553, l1596, host)?;
                                    l1598 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1599 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1599, 0u32, l1597)?;
                                    ops::i32_store8(vm, 0, l1599, 1u32, l1598)?;
                                    s_i32_0 = l1599;
                                } else {
                                    l1600 = 0i32;
                                    l1601 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1602 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1602, 0u32, l1600)?;
                                    ops::i32_store8(vm, 0, l1602, 1u32, l1601)?;
                                    s_i32_0 = l1602;
                                }
                            }
                            l1603 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1603, 0u32)?;
                            'blk_368: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1603, 1u32)?;
                                    l1604 = s_i32_0;
                                    s_i32_0 = l1604;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l1605 = s_i32_0;
                            'blk_369: {
                                if ops::i32_eqz(l1605) != 0 {
                                    l1606 = l1550;
                                    l1607 = l1595;
                                    s_i32_1 = ops::i32_load(vm, 0, l1606, 4u32)?;
                                    'blk_370: {
                                        if ops::i64_lt_u(l1607, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1608 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1606, l1607, host)?;
                                            l1609 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1610 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1610, 0u32, l1608)?;
                                            ops::i32_store(vm, 0, l1610, 4u32, l1609)?;
                                            s_i32_0 = l1610;
                                        } else {
                                            l1611 = 0i32;
                                            l1612 = 0i32;
                                            l1613 = 0i32;
                                            l1614 = 0i32;
                                            l1615 = 0i32;
                                            l1616 = 0i32;
                                            l1617 = 0i32;
                                            l1618 = 0i64;
                                            l1619 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1620 = s_i32_0;
                                            ops::i64_store(vm, 0, l1620, 0u32, l1618)?;
                                            ops::i64_store(vm, 0, l1620, 8u32, l1619)?;
                                            l1621 = l1620;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1622 = s_i32_0;
                                            ops::i32_store(vm, 0, l1622, 0u32, ops::i32_add(l1622, 16i32))?;
                                            ops::i32_store(vm, 0, l1622, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1622, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1622, 12u32, 1i32)?;
                                            l1623 = l1622;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1624 = s_i32_0;
                                            ops::i32_store(vm, 0, l1624, 0u32, ops::i32_add(l1624, 16i32))?;
                                            ops::i32_store(vm, 0, l1624, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1624, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1624, 12u32, 1i32)?;
                                            l1625 = l1624;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1626 = s_i32_0;
                                            ops::i32_store(vm, 0, l1626, 0u32, ops::i32_add(l1626, 16i32))?;
                                            ops::i32_store(vm, 0, l1626, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1626, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1626, 12u32, 1i32)?;
                                            l1627 = l1626;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1628 = s_i32_0;
                                            ops::i32_store(vm, 0, l1628, 0u32, ops::i32_add(l1628, 16i32))?;
                                            ops::i32_store(vm, 0, l1628, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1628, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1628, 12u32, 1i32)?;
                                            l1629 = l1628;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1630 = s_i32_0;
                                            ops::i32_store(vm, 0, l1630, 0u32, ops::i32_add(l1630, 16i32))?;
                                            ops::i32_store(vm, 0, l1630, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1630, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1630, 12u32, 1i32)?;
                                            l1631 = l1630;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1632 = s_i32_0;
                                            ops::i32_store(vm, 0, l1632, 0u32, ops::i32_add(l1632, 16i32))?;
                                            ops::i32_store(vm, 0, l1632, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1632, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1632, 12u32, 1i32)?;
                                            l1633 = l1632;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1634 = s_i32_0;
                                            ops::i32_store(vm, 0, l1634, 0u32, ops::i32_add(l1634, 16i32))?;
                                            ops::i32_store(vm, 0, l1634, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1634, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1634, 12u32, 1i32)?;
                                            l1635 = l1634;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1636 = s_i32_0;
                                            ops::i32_store(vm, 0, l1636, 0u32, ops::i32_add(l1636, 16i32))?;
                                            ops::i32_store(vm, 0, l1636, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1636, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1636, 12u32, 1i32)?;
                                            l1637 = l1636;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1638 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1638, 0u32, l1612)?;
                                            ops::i32_store8(vm, 0, l1638, 1u32, l1613)?;
                                            ops::i32_store8(vm, 0, l1638, 2u32, l1614)?;
                                            ops::i32_store8(vm, 0, l1638, 3u32, l1615)?;
                                            ops::i32_store8(vm, 0, l1638, 4u32, l1616)?;
                                            ops::i32_store8(vm, 0, l1638, 5u32, l1617)?;
                                            ops::i32_store(vm, 0, l1638, 8u32, l1621)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1638, 12u32, l1623)?;
                                            ops::i32_store(vm, 0, l1638, 16u32, l1625)?;
                                            ops::i32_store(vm, 0, l1638, 20u32, l1627)?;
                                            ops::i32_store(vm, 0, l1638, 24u32, l1629)?;
                                            ops::i32_store(vm, 0, l1638, 28u32, l1631)?;
                                            ops::i32_store(vm, 0, l1638, 32u32, l1633)?;
                                            ops::i32_store(vm, 0, l1638, 36u32, l1635)?;
                                            ops::i32_store(vm, 0, l1638, 40u32, l1637)?;
                                            l1639 = l1638;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1640 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1640, 0u32, l1611)?;
                                            ops::i32_store(vm, 0, l1640, 4u32, l1639)?;
                                            s_i32_0 = l1640;
                                        }
                                    }
                                    l1641 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1641, 0u32)?;
                                    'blk_371: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1641, 4u32)?;
                                            l1642 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1642, 0u32)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1643 = s_i32_0;
                                    'blk_372: {
                                        if l1643 != 0 {
                                            l1556 = l1595;
                                            break 'blk_365;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l1595 = ops::i64_add(l1595, 1i64);
                            continue 'blk_366;
                            break 'blk_366;
                        }
                    }
                    'blk_373: {
                        if ops::i64_eq(l1556, -1i64) != 0 {
                            l1644 = 0i64;
                            'blk_374: {
                                'blk_375: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l1644, l1551)) != 0 {
                                        break 'blk_374;
                                    }
                                    l1645 = l1644;
                                    s_i32_1 = ops::i32_load(vm, 0, l1553, 4u32)?;
                                    'blk_376: {
                                        if ops::i64_lt_u(l1645, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1646 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 32usize, l1553, l1645, host)?;
                                            l1647 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1648 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1648, 0u32, l1646)?;
                                            ops::i32_store8(vm, 0, l1648, 1u32, l1647)?;
                                            s_i32_0 = l1648;
                                        } else {
                                            l1649 = 0i32;
                                            l1650 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1651 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1651, 0u32, l1649)?;
                                            ops::i32_store8(vm, 0, l1651, 1u32, l1650)?;
                                            s_i32_0 = l1651;
                                        }
                                    }
                                    l1652 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1652, 0u32)?;
                                    'blk_377: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1652, 1u32)?;
                                            l1653 = s_i32_0;
                                            s_i32_0 = l1653;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l1654 = s_i32_0;
                                    'blk_378: {
                                        if ops::i32_eqz(l1654) != 0 {
                                            l1556 = l1644;
                                            break 'blk_374;
                                        } else {
                                        }
                                    }
                                    l1644 = ops::i64_add(l1644, 1i64);
                                    continue 'blk_375;
                                    break 'blk_375;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_379: {
                if ops::i64_eq(l1556, -1i64) != 0 {
                    break 'blk_348;
                } else {
                }
            }
            l1655 = l1556;
            l1656 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l1553, 4u32)?;
            'blk_380: {
                if ops::i64_lt_u(l1655, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 33usize, l1553, l1655, l1656, host)?;
                    l1657 = 1i32;
                    l1658 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1659 = s_i32_0;
                    ops::i32_store8(vm, 0, l1659, 0u32, l1657)?;
                    ops::i32_store8(vm, 0, l1659, 1u32, l1658)?;
                    s_i32_0 = l1659;
                } else {
                    l1660 = 0i32;
                    l1661 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1662 = s_i32_0;
                    ops::i32_store8(vm, 0, l1662, 0u32, l1660)?;
                    ops::i32_store8(vm, 0, l1662, 1u32, l1661)?;
                    s_i32_0 = l1662;
                }
            }
            l1663 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1663, 0u32)?;
            'blk_381: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1663, 1u32)?;
                    l1664 = s_i32_0;
                }
            }
            l1665 = l1550;
            l1666 = l1556;
            s_i32_1 = ops::i32_load(vm, 0, l1665, 4u32)?;
            'blk_382: {
                if ops::i64_lt_u(l1666, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l1667 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 30usize, l1665, l1666, host)?;
                    l1668 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1669 = s_i32_0;
                    ops::i32_store8(vm, 0, l1669, 0u32, l1667)?;
                    ops::i32_store(vm, 0, l1669, 4u32, l1668)?;
                    s_i32_0 = l1669;
                } else {
                    l1670 = 0i32;
                    l1671 = 0i32;
                    l1672 = 0i32;
                    l1673 = 0i32;
                    l1674 = 0i32;
                    l1675 = 0i32;
                    l1676 = 0i32;
                    l1677 = 0i64;
                    l1678 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1679 = s_i32_0;
                    ops::i64_store(vm, 0, l1679, 0u32, l1677)?;
                    ops::i64_store(vm, 0, l1679, 8u32, l1678)?;
                    l1680 = l1679;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1681 = s_i32_0;
                    ops::i32_store(vm, 0, l1681, 0u32, ops::i32_add(l1681, 16i32))?;
                    ops::i32_store(vm, 0, l1681, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1681, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1681, 12u32, 1i32)?;
                    l1682 = l1681;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1683 = s_i32_0;
                    ops::i32_store(vm, 0, l1683, 0u32, ops::i32_add(l1683, 16i32))?;
                    ops::i32_store(vm, 0, l1683, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1683, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1683, 12u32, 1i32)?;
                    l1684 = l1683;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1685 = s_i32_0;
                    ops::i32_store(vm, 0, l1685, 0u32, ops::i32_add(l1685, 16i32))?;
                    ops::i32_store(vm, 0, l1685, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1685, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1685, 12u32, 1i32)?;
                    l1686 = l1685;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1687 = s_i32_0;
                    ops::i32_store(vm, 0, l1687, 0u32, ops::i32_add(l1687, 16i32))?;
                    ops::i32_store(vm, 0, l1687, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1687, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1687, 12u32, 1i32)?;
                    l1688 = l1687;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1689 = s_i32_0;
                    ops::i32_store(vm, 0, l1689, 0u32, ops::i32_add(l1689, 16i32))?;
                    ops::i32_store(vm, 0, l1689, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1689, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1689, 12u32, 1i32)?;
                    l1690 = l1689;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1691 = s_i32_0;
                    ops::i32_store(vm, 0, l1691, 0u32, ops::i32_add(l1691, 16i32))?;
                    ops::i32_store(vm, 0, l1691, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1691, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1691, 12u32, 1i32)?;
                    l1692 = l1691;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1693 = s_i32_0;
                    ops::i32_store(vm, 0, l1693, 0u32, ops::i32_add(l1693, 16i32))?;
                    ops::i32_store(vm, 0, l1693, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1693, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1693, 12u32, 1i32)?;
                    l1694 = l1693;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1695 = s_i32_0;
                    ops::i32_store(vm, 0, l1695, 0u32, ops::i32_add(l1695, 16i32))?;
                    ops::i32_store(vm, 0, l1695, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1695, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1695, 12u32, 1i32)?;
                    l1696 = l1695;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l1697 = s_i32_0;
                    ops::i32_store8(vm, 0, l1697, 0u32, l1671)?;
                    ops::i32_store8(vm, 0, l1697, 1u32, l1672)?;
                    ops::i32_store8(vm, 0, l1697, 2u32, l1673)?;
                    ops::i32_store8(vm, 0, l1697, 3u32, l1674)?;
                    ops::i32_store8(vm, 0, l1697, 4u32, l1675)?;
                    ops::i32_store8(vm, 0, l1697, 5u32, l1676)?;
                    ops::i32_store(vm, 0, l1697, 8u32, l1680)?;
                    ops::i32_store(vm, 0, l1697, 12u32, l1682)?;
                    ops::i32_store(vm, 0, l1697, 16u32, l1684)?;
                    ops::i32_store(vm, 0, l1697, 20u32, l1686)?;
                    ops::i32_store(vm, 0, l1697, 24u32, l1688)?;
                    ops::i32_store(vm, 0, l1697, 28u32, l1690)?;
                    ops::i32_store(vm, 0, l1697, 32u32, l1692)?;
                    ops::i32_store(vm, 0, l1697, 36u32, l1694)?;
                    ops::i32_store(vm, 0, l1697, 40u32, l1696)?;
                    l1698 = l1697;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1699 = s_i32_0;
                    ops::i32_store8(vm, 0, l1699, 0u32, l1670)?;
                    ops::i32_store(vm, 0, l1699, 4u32, l1698)?;
                    s_i32_0 = l1699;
                }
            }
            l1700 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1700, 0u32)?;
            'blk_383: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1700, 4u32)?;
                    l1701 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1701, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1554, s_i32_1, host)?;
                } else {
                }
            }
            l1555 = ops::i64_add(l1555, 1i64);
            continue 'blk_349;
            break 'blk_349;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1554, l1, host)?;
    l1702 = l10;
    l1703 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1554, host)?;
    l1704 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l1705 = s_i32_0;
    ops::i32_store(vm, 0, l1705, 0u32, l1702)?;
    ops::i32_store8(vm, 0, l1705, 4u32, l1703)?;
    ops::i32_store(vm, 0, l1705, 8u32, l1704)?;
    l1706 = l1705;
    return Ok(l1706);
    }

    #[inline(never)]
    pub fn f_3fba3dcf2d48(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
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
    let mut l79: i32 = 0i32;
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
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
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
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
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
    let mut l191: i64 = 0i64;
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
    let mut l202: i64 = 0i64;
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i32 = 0i32;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = 1116692i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, 128i64, host)?;
    l7 = s_i32_0;
    l8 = 68i64;
    l9 = 1i32;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l7, l8, l9, host)?;
            l10 = 1i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
            ops::i32_store8(vm, 0, l12, 1u32, l11)?;
            s_i32_0 = l12;
        } else {
            l13 = 0i32;
            l14 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
            ops::i32_store8(vm, 0, l15, 1u32, l14)?;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 1u32)?;
            l17 = s_i32_0;
        }
    }
    l18 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    l20 = s_i32_0;
    l21 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l21, l20) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l19, ops::i32_mul(l21, 4i32)), 0u32)?;
            l22 = s_i32_0;
            'blk_5: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l22, host)?;
                l23 = s_i32_0;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_6: {
                    if ops::i32_ne(l23, s_i32_1) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l23, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_7: {
                    if s_i32_0 != 0 {
                        l24 = ops::i64_sub(ops::i64_extend_i32_u(l23), 2512i64);
                        l25 = l24;
                        s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                        'blk_8: {
                            if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                l26 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l7, l25, host)?;
                                l27 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l28 = s_i32_0;
                                ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                                ops::i32_store8(vm, 0, l28, 1u32, l27)?;
                                s_i32_0 = l28;
                            } else {
                                l29 = 0i32;
                                l30 = 0i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                l31 = s_i32_0;
                                ops::i32_store8(vm, 0, l31, 0u32, l29)?;
                                ops::i32_store8(vm, 0, l31, 1u32, l30)?;
                                s_i32_0 = l31;
                            }
                        }
                        l32 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                        'blk_9: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l32, 1u32)?;
                                l33 = s_i32_0;
                                s_i32_0 = l33;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l34 = s_i32_0;
                        'blk_10: {
                            if ops::i32_eqz(l34) != 0 {
                                l35 = l24;
                                l36 = 1i32;
                                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                'blk_11: {
                                    if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l7, l35, l36, host)?;
                                        l37 = 1i32;
                                        l38 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l39 = s_i32_0;
                                        ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                                        ops::i32_store8(vm, 0, l39, 1u32, l38)?;
                                        s_i32_0 = l39;
                                    } else {
                                        l40 = 0i32;
                                        l41 = 2i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l42 = s_i32_0;
                                        ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                                        ops::i32_store8(vm, 0, l42, 1u32, l41)?;
                                        s_i32_0 = l42;
                                    }
                                }
                                l43 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                'blk_12: {
                                    if s_i32_0 != 0 {
                                    } else {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l43, 1u32)?;
                                        l44 = s_i32_0;
                                    }
                                }
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l22, host)?;
                            } else {
                            }
                        }
                        'blk_13: {
                            if ops::i32_eq(l23, 2535i32) != 0 {
                                l45 = 24i64;
                                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                'blk_14: {
                                    if ops::i64_lt_u(l45, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l46 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l7, l45, host)?;
                                        l47 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l48 = s_i32_0;
                                        ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                                        ops::i32_store8(vm, 0, l48, 1u32, l47)?;
                                        s_i32_0 = l48;
                                    } else {
                                        l49 = 0i32;
                                        l50 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l51 = s_i32_0;
                                        ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                                        ops::i32_store8(vm, 0, l51, 1u32, l50)?;
                                        s_i32_0 = l51;
                                    }
                                }
                                l52 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                                'blk_15: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l52, 1u32)?;
                                        l53 = s_i32_0;
                                        s_i32_0 = l53;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                l54 = s_i32_0;
                                'blk_16: {
                                    if ops::i32_eqz(l54) != 0 {
                                        l55 = 24i64;
                                        l56 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                        'blk_17: {
                                            if ops::i64_lt_u(l55, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l7, l55, l56, host)?;
                                                l57 = 1i32;
                                                l58 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l59 = s_i32_0;
                                                ops::i32_store8(vm, 0, l59, 0u32, l57)?;
                                                ops::i32_store8(vm, 0, l59, 1u32, l58)?;
                                                s_i32_0 = l59;
                                            } else {
                                                l60 = 0i32;
                                                l61 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l62 = s_i32_0;
                                                ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                                                ops::i32_store8(vm, 0, l62, 1u32, l61)?;
                                                s_i32_0 = l62;
                                            }
                                        }
                                        l63 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                        'blk_18: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l63, 1u32)?;
                                                l64 = s_i32_0;
                                            }
                                        }
                                        l65 = 1116648i64;
                                        l66 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l67 = s_i32_1;
                                        ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                        ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l67, host)?;
                                    } else {
                                    }
                                }
                            } else {
                                'blk_19: {
                                    if ops::i32_eq(l23, 2536i32) != 0 {
                                        l68 = 23i64;
                                        s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                        'blk_20: {
                                            if ops::i64_lt_u(l68, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l69 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l7, l68, host)?;
                                                l70 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l71 = s_i32_0;
                                                ops::i32_store8(vm, 0, l71, 0u32, l69)?;
                                                ops::i32_store8(vm, 0, l71, 1u32, l70)?;
                                                s_i32_0 = l71;
                                            } else {
                                                l72 = 0i32;
                                                l73 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l74 = s_i32_0;
                                                ops::i32_store8(vm, 0, l74, 0u32, l72)?;
                                                ops::i32_store8(vm, 0, l74, 1u32, l73)?;
                                                s_i32_0 = l74;
                                            }
                                        }
                                        l75 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                                        'blk_21: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l75, 1u32)?;
                                                l76 = s_i32_0;
                                                s_i32_0 = l76;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        l77 = s_i32_0;
                                        'blk_22: {
                                            if ops::i32_eqz(l77) != 0 {
                                                l78 = 23i64;
                                                l79 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                                                'blk_23: {
                                                    if ops::i64_lt_u(l78, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 5usize, l7, l78, l79, host)?;
                                                        l80 = 1i32;
                                                        l81 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l82 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                                                        ops::i32_store8(vm, 0, l82, 1u32, l81)?;
                                                        s_i32_0 = l82;
                                                    } else {
                                                        l83 = 0i32;
                                                        l84 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l85 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l85, 0u32, l83)?;
                                                        ops::i32_store8(vm, 0, l85, 1u32, l84)?;
                                                        s_i32_0 = l85;
                                                    }
                                                }
                                                l86 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
                                                'blk_24: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l86, 1u32)?;
                                                        l87 = s_i32_0;
                                                    }
                                                }
                                                l88 = 1116647i64;
                                                l89 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l90 = s_i32_1;
                                                ops::i64_store(vm, 0, l90, 0u32, l88)?;
                                                ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l90, host)?;
                                            } else {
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
            }
            l21 = ops::i32_add(l21, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l91 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 512i64), host)?;
    l92 = s_i32_0;
    l93 = 1114671i64;
    l94 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l95 = s_i32_1;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l95, host)?;
    l96 = 1114387i64;
    l97 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l98 = s_i32_1;
    ops::i64_store(vm, 0, l98, 0u32, l96)?;
    ops::i64_store(vm, 0, l98, 8u32, l97)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l98, host)?;
    l99 = 1114387i64;
    l100 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l101 = s_i32_1;
    ops::i64_store(vm, 0, l101, 0u32, l99)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l101, host)?;
    l102 = 1114723i64;
    l103 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l104 = s_i32_0;
    ops::i64_store(vm, 0, l104, 0u32, l102)?;
    ops::i64_store(vm, 0, l104, 8u32, l103)?;
    l105 = l104;
    l106 = 1114683i64;
    l107 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l108 = s_i32_0;
    ops::i64_store(vm, 0, l108, 0u32, l106)?;
    ops::i64_store(vm, 0, l108, 8u32, l107)?;
    l109 = l108;
    l110 = 1114726i64;
    l111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l114 = s_i32_0;
    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
    ops::i32_store(vm, 0, l114, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l114, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l114, 16u32, l105)?;
    ops::i32_store(vm, 0, l114, 20u32, l109)?;
    ops::i32_store(vm, 0, l114, 24u32, l113)?;
    l115 = l114;
    l116 = l91;
    s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
    l117 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l116, 4u32)?;
    l118 = s_i32_0;
    l119 = 0i32;
    'blk_25: {
        'blk_26: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l119, l118) != 0 {
                break 'blk_25;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l117, ops::i32_mul(l119, 4i32)), 0u32)?;
            l120 = s_i32_0;
            'blk_27: {
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
                l121 = s_i32_0;
                l122 = l115;
                s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                l123 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                l124 = s_i32_0;
                l125 = 0i32;
                'blk_28: {
                    'blk_29: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l125, l124) != 0 {
                            break 'blk_28;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l123, ops::i32_mul(l125, 4i32)), 0u32)?;
                        l126 = s_i32_0;
                        'blk_30: {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l2, l120, l126, host)?;
                            l127 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l127, 4u32)?;
                            'blk_31: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l128 = l2;
                                    l129 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l127, 12u32)?;
                                    l130 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l131 = s_i32_0;
                                    ops::i32_store(vm, 0, l131, 0u32, l128)?;
                                    ops::i32_store8(vm, 0, l131, 4u32, l129)?;
                                    ops::i32_store(vm, 0, l131, 8u32, l130)?;
                                    l132 = l131;
                                    return Ok(l132);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l127, 8u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
                            l134 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l133, 4u32)?;
                            l135 = s_i32_0;
                            l136 = 0i32;
                            'blk_32: {
                                'blk_33: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l136, l135) != 0 {
                                        break 'blk_32;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l134, ops::i32_mul(l136, 4i32)), 0u32)?;
                                    l137 = s_i32_0;
                                    'blk_34: {
                                        s_i32_0 = ops::i32_load(vm, 0, l137, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                        l138 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l138, host)?;
                                        'blk_35: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        l139 = 1114758i64;
                                        l140 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l141 = s_i32_2;
                                        ops::i64_store(vm, 0, l141, 0u32, l139)?;
                                        ops::i64_store(vm, 0, l141, 8u32, l140)?;
                                        s_i32_4 = ops::i32_load(vm, 0, l137, 0u32)?;
                                        s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_4, host)?;
                                        l142 = 1114112i64;
                                        l143 = 0i64;
                                        s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l144 = s_i32_6;
                                        ops::i64_store(vm, 0, l144, 0u32, l142)?;
                                        ops::i64_store(vm, 0, l144, 8u32, l143)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, l2, 1i32, l141, 1i32, s_i32_4, 0i32, l144, host)?;
                                        l145 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l145, 4u32)?;
                                        'blk_36: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l146 = l2;
                                                l147 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l145, 12u32)?;
                                                l148 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l149 = s_i32_0;
                                                ops::i32_store(vm, 0, l149, 0u32, l146)?;
                                                ops::i32_store8(vm, 0, l149, 4u32, l147)?;
                                                ops::i32_store(vm, 0, l149, 8u32, l148)?;
                                                l150 = l149;
                                                return Ok(l150);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        'blk_37: {
                                            if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l2, l138, host)?;
                                        l151 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l151, 0u32)?;
                                        l2 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                        'blk_38: {
                                            if s_i32_0 != 0 {
                                                l152 = l2;
                                                l153 = 0i32;
                                                s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                                                l154 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                l155 = s_i32_0;
                                                ops::i32_store(vm, 0, l155, 0u32, l152)?;
                                                ops::i32_store8(vm, 0, l155, 4u32, l153)?;
                                                ops::i32_store(vm, 0, l155, 8u32, l154)?;
                                                l156 = l155;
                                                return Ok(l156);
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l151, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                        'blk_39: {
                                            if s_i32_0 != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l151, 8u32)?;
                                        l157 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l157, host)?;
                                        'blk_40: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l157, host)?;
                                            }
                                        }
                                        'blk_41: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_34;
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
                                        l158 = s_i32_0;
                                        l159 = 1114112i64;
                                        l160 = 0i64;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l161 = s_i32_2;
                                        ops::i64_store(vm, 0, l161, 0u32, l159)?;
                                        ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 20usize, l157, 0i64, l161, host)?;
                                        l162 = 1116039i64;
                                        l163 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l164 = s_i32_1;
                                        ops::i64_store(vm, 0, l164, 0u32, l162)?;
                                        ops::i64_store(vm, 0, l164, 8u32, l163)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, l164, host)?;
                                        'blk_42: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l165 = 1116039i64;
                                                l166 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l167 = s_i32_1;
                                                ops::i64_store(vm, 0, l167, 0u32, l165)?;
                                                ops::i64_store(vm, 0, l167, 8u32, l166)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l158, l167, host)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l158, l157, host)?;
                                                l168 = 1116040i64;
                                                l169 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l170 = s_i32_1;
                                                ops::i64_store(vm, 0, l170, 0u32, l168)?;
                                                ops::i64_store(vm, 0, l170, 8u32, l169)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l158, l170, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l158, l157, host)?;
                                            }
                                        }
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l158, host)?;
                                        l171 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
                                        l172 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l172, 0u32)?;
                                        l173 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l172, 4u32)?;
                                        l174 = s_i32_0;
                                        l175 = 0i32;
                                        'blk_43: {
                                            'blk_44: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l175, l174) != 0 {
                                                    break 'blk_43;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l173, ops::i32_mul(l175, 4i32)), 0u32)?;
                                                l176 = s_i32_0;
                                                'blk_45: {
                                                    s_i32_0 = ops::i32_load(vm, 0, l176, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                                                    l177 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l179 = s_i32_0;
                                                    ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                                                    ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                                                    l178 = l179;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l177, host)?;
                                                    'blk_46: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l2, l177, host)?;
                                                            l180 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l180, 0u32)?;
                                                            l2 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l180, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, 2i32, host)?;
                                                            'blk_47: {
                                                                if s_i32_0 != 0 {
                                                                    l181 = l2;
                                                                    l182 = 0i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l180, 8u32)?;
                                                                    l183 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l184 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l184, 0u32, l181)?;
                                                                    ops::i32_store8(vm, 0, l184, 4u32, l182)?;
                                                                    ops::i32_store(vm, 0, l184, 8u32, l183)?;
                                                                    l185 = l184;
                                                                    return Ok(l185);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l180, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, 1i32, host)?;
                                                            'blk_48: {
                                                                if s_i32_0 != 0 {
                                                                    break 'blk_45;
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l180, 8u32)?;
                                                            l178 = s_i32_0;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l176, 12u32)?;
                                                            l186 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                                            l187 = s_i32_0;
                                                            ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                                                            ops::i32_store(vm, 0, l187, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l187, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l187, 16u32, l186)?;
                                                            l178 = l187;
                                                        }
                                                    }
                                                    l188 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                                                    l189 = ops::i64_extend_i32_u(s_i32_0);
                                                    l190 = 0i64;
                                                    'blk_49: {
                                                        'blk_50: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_eqz(ops::i64_lt_u(l190, l189)) != 0 {
                                                                break 'blk_49;
                                                            }
                                                            l191 = l190;
                                                            s_i32_1 = ops::i32_load(vm, 0, l121, 4u32)?;
                                                            'blk_51: {
                                                                if ops::i64_lt_u(l191, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    l192 = 1i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l121, l191, host)?;
                                                                    l193 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l194 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l194, 0u32, l192)?;
                                                                    ops::i32_store(vm, 0, l194, 4u32, l193)?;
                                                                    s_i32_0 = l194;
                                                                } else {
                                                                    l195 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l196 = s_i32_0;
                                                                    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                                                                    ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                                                                    l197 = l196;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                    l198 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l198, 0u32, l195)?;
                                                                    ops::i32_store(vm, 0, l198, 4u32, l197)?;
                                                                    s_i32_0 = l198;
                                                                }
                                                            }
                                                            l199 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l199, 0u32)?;
                                                            'blk_52: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l199, 4u32)?;
                                                                    l200 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 25usize, l200, l178, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            l201 = s_i32_0;
                                                            'blk_53: {
                                                                if l201 != 0 {
                                                                    l188 = 1i32;
                                                                    break 'blk_49;
                                                                } else {
                                                                }
                                                            }
                                                            l190 = ops::i64_add(l190, 1i64);
                                                            continue 'blk_50;
                                                            break 'blk_50;
                                                        }
                                                    }
                                                    'blk_54: {
                                                        if l188 != 0 {
                                                            break 'blk_45;
                                                        } else {
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l121, l178, host)?;
                                                    l202 = 1114626i64;
                                                    l203 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l204 = s_i32_1;
                                                    ops::i64_store(vm, 0, l204, 0u32, l202)?;
                                                    ops::i64_store(vm, 0, l204, 8u32, l203)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l204, host)?;
                                                    l205 = 1114422i64;
                                                    l206 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l207 = s_i32_1;
                                                    ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                                    ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l207, host)?;
                                                    l208 = 1114387i64;
                                                    l209 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l210 = s_i32_1;
                                                    ops::i64_store(vm, 0, l210, 0u32, l208)?;
                                                    ops::i64_store(vm, 0, l210, 8u32, l209)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l210, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l120, host)?;
                                                    l211 = l178;
                                                    s_i32_0 = ops::i32_load(vm, 0, l211, 0u32)?;
                                                    l212 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l211, 4u32)?;
                                                    l213 = s_i32_0;
                                                    l214 = 0i32;
                                                    'blk_55: {
                                                        'blk_56: loop {
                                                            vm.deduct_1(host)?;
                                                            if ops::i32_ge_u(l214, l213) != 0 {
                                                                break 'blk_55;
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l212, ops::i32_mul(l214, 4i32)), 0u32)?;
                                                            l215 = s_i32_0;
                                                            'blk_57: {
                                                                l216 = 1114424i64;
                                                                l217 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                l218 = s_i32_1;
                                                                ops::i64_store(vm, 0, l218, 0u32, l216)?;
                                                                ops::i64_store(vm, 0, l218, 8u32, l217)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l218, host)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l215, host)?;
                                                            }
                                                            l214 = ops::i32_add(l214, 1i32);
                                                            continue 'blk_56;
                                                            break 'blk_56;
                                                        }
                                                    }
                                                    l219 = 1114423i64;
                                                    l220 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l221 = s_i32_1;
                                                    ops::i64_store(vm, 0, l221, 0u32, l219)?;
                                                    ops::i64_store(vm, 0, l221, 8u32, l220)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l221, host)?;
                                                    l222 = 1114424i64;
                                                    l223 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l224 = s_i32_1;
                                                    ops::i64_store(vm, 0, l224, 0u32, l222)?;
                                                    ops::i64_store(vm, 0, l224, 8u32, l223)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l224, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l92, l171, host)?;
                                                    l225 = 1114627i64;
                                                    l226 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l227 = s_i32_1;
                                                    ops::i64_store(vm, 0, l227, 0u32, l225)?;
                                                    ops::i64_store(vm, 0, l227, 8u32, l226)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l227, host)?;
                                                }
                                                l175 = ops::i32_add(l175, 1i32);
                                                continue 'blk_44;
                                                break 'blk_44;
                                            }
                                        }
                                    }
                                    l136 = ops::i32_add(l136, 1i32);
                                    continue 'blk_33;
                                    break 'blk_33;
                                }
                            }
                        }
                        l125 = ops::i32_add(l125, 1i32);
                        continue 'blk_29;
                        break 'blk_29;
                    }
                }
            }
            l119 = ops::i32_add(l119, 1i32);
            continue 'blk_26;
            break 'blk_26;
        }
    }
    l228 = 1114672i64;
    l229 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l230 = s_i32_1;
    ops::i64_store(vm, 0, l230, 0u32, l228)?;
    ops::i64_store(vm, 0, l230, 8u32, l229)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l92, l230, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l92, l1, host)?;
    l231 = l2;
    l232 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l92, host)?;
    l233 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l234 = s_i32_0;
    ops::i32_store(vm, 0, l234, 0u32, l231)?;
    ops::i32_store8(vm, 0, l234, 4u32, l232)?;
    ops::i32_store(vm, 0, l234, 8u32, l233)?;
    l235 = l234;
    return Ok(l235);
    }

    #[inline(never)]
    pub fn f_56e04e8bb4be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = -3750763034362895579i64;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_mul(ops::i64_xor(l1, ops::i64_extend_i32_u(s_i32_1)), 1099511628211i64);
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, s_i32_1, host)?;
                l1 = ops::i64_mul(ops::i64_xor(l1, s_i64_1), 1099511628211i64);
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l7 = l1;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_95410fcf1b60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            l1 = 1i32;
            return Ok(l1);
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
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_4da46e0b3609(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, l3)?;
            ops::i32_store8(vm, 0, l6, 4u32, l4)?;
            ops::i32_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_ge_u(l8, 4096i64) != 0 {
            s_i64_0 = 4096i64;
        } else {
            s_i64_0 = 256i64;
        }
    }
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(l8, l9), host)?;
    l10 = s_i32_0;
    l11 = l0;
    l12 = 0i32;
    l13 = 0i32;
    l14 = 0i32;
    l15 = 0i32;
    l16 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l17 = s_i32_0;
    l18 = 0i32;
    l19 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, l8)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l19, s_i32_2, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l20, host)?;
            l21 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l21, 255i32) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                    l22 = ops::i64_add(l19, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l22, l8) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l22, s_i32_2, host)?;
                            l23 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l23, host)?;
                            l17 = s_i32_0;
                            l18 = 1i32;
                            l19 = ops::i64_add(l22, 1i64);
                        } else {
                            l17 = 255i32;
                            l18 = 1i32;
                            l19 = l22;
                        }
                    }
                    continue 'blk_4;
                } else {
                }
            }
            'blk_7: {
                if l12 != 0 {
                    'blk_8: {
                        if ops::i32_eq(l21, l13) != 0 {
                            l12 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_9: {
                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l24, host)?;
                                    'blk_11: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l24, host)?;
                                            l25 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    l26 = l25;
                                                    return Ok(l26);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l25, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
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
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_15: {
                if l14 != 0 {
                    'blk_16: {
                        if ops::i32_eq(l21, 271i32) != 0 {
                            l14 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            'blk_17: {
                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_18: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l27, host)?;
                                    'blk_19: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l27, host)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    l29 = l28;
                                                    return Ok(l29);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_21: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l28, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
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
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_23: {
                if l15 != 0 {
                    'blk_24: {
                        if ops::i32_eq(l21, 261i32) != 0 {
                            l15 = 0i32;
                            l16 = 0i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            'blk_25: {
                                if ops::i32_eqz(l16) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                    'blk_26: {
                                        if ops::i32_eq(l21, s_i32_1) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                    l30 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l30, host)?;
                                    'blk_28: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            'blk_29: {
                                                if ops::i32_eqz(l18) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_30: {
                                                        if ops::i32_ne(l17, 616i32) != 0 {
                                                            s_i32_0 = ops::i32_ne(l17, 640i32);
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
                                    l31 = s_i32_0;
                                    'blk_31: {
                                        if l31 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l30, host)?;
                                            l32 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    l33 = l32;
                                                    return Ok(l33);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                            'blk_33: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l32, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, s_i32_1, host)?;
                                                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    l17 = s_i32_0;
                                                    vm.deduct_1(host)?;
                                                    l18 = 1i32;
                                                    l19 = ops::i64_add(l19, 1i64);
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
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        }
                    }
                    l17 = l21;
                    vm.deduct_1(host)?;
                    l18 = 1i32;
                    l19 = ops::i64_add(l19, 1i64);
                    continue 'blk_4;
                } else {
                }
            }
            'blk_35: {
                if ops::i32_eq(l21, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l21, 247i32);
                }
            }
            'blk_36: {
                if s_i32_0 != 0 {
                    l12 = 1i32;
                    l13 = 248i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                } else {
                    'blk_37: {
                        if ops::i32_eq(l21, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l21, 250i32);
                        }
                    }
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l12 = 1i32;
                            l13 = 251i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                        } else {
                            'blk_39: {
                                if ops::i32_eq(l21, 270i32) != 0 {
                                    l14 = 1i32;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                } else {
                                    'blk_40: {
                                        if ops::i32_eq(l21, 260i32) != 0 {
                                            l15 = 1i32;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l19, 1i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l34 = s_i32_0;
                                            s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, ops::i64_add(l19, 2i64), s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                                            l35 = s_i32_0;
                                            'blk_41: {
                                                if ops::i32_eq(l34, 640i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_42: {
                                                        if ops::i32_eq(l34, 262i32) != 0 {
                                                            s_i32_0 = ops::i32_eq(l35, 640i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                }
                                            }
                                            l16 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                        } else {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                                            'blk_43: {
                                                if ops::i32_eq(l21, s_i32_1) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l20, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_44: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l20, host)?;
                                                    l36 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l36, host)?;
                                                    'blk_45: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            'blk_46: {
                                                                if ops::i32_eqz(l18) != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    'blk_47: {
                                                                        if ops::i32_ne(l17, 616i32) != 0 {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l17, host)?;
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
                                                    l37 = s_i32_0;
                                                    'blk_48: {
                                                        if l37 != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l11, l36, host)?;
                                                            l38 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                                                            l11 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                            'blk_49: {
                                                                if s_i32_0 != 0 {
                                                                    l39 = l38;
                                                                    vm.deduct_1(host)?;
                                                                    return Ok(l39);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
                                                            vm.deduct_1(host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                            'blk_50: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                                                                    l40 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l40, host)?;
                                                                    'blk_51: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l40, host)?;
                                                                            'blk_52: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l40, host)?;
                                                                                    'blk_53: {
                                                                                        if s_i32_0 != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l40, host)?;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    'blk_54: {
                                                                        if s_i32_0 != 0 {
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l10, l40, host)?;
                                                                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                            l17 = s_i32_0;
                                                                            l18 = 1i32;
                                                                            l19 = ops::i64_add(l19, 1i64);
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
                                                } else {
                                                }
                                            }
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l20, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l17 = l21;
            l18 = 1i32;
            l19 = ops::i64_add(l19, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l41 = l11;
    l42 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l10, host)?;
    l43 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l44 = s_i32_0;
    ops::i32_store(vm, 0, l44, 0u32, l41)?;
    ops::i32_store8(vm, 0, l44, 4u32, l42)?;
    ops::i32_store(vm, 0, l44, 8u32, l43)?;
    l45 = l44;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_28593beb22d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 2i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 246i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l3, 247i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 248i32;
        } else {
            'blk_4: {
                if ops::i32_eq(l3, 249i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l3, 250i32);
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 251i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l4 = s_i32_0;
    'blk_6: {
        if ops::i32_eq(l4, 0i32) != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 1i64;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_7;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l6, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l7 = s_i32_0;
            'blk_9: {
                if ops::i32_eq(l7, 255i32) != 0 {
                    l6 = ops::i64_add(l6, 2i64);
                    'blk_10: {
                        if ops::i64_gt_u(l6, l1) != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eq(l7, l4) != 0 {
                            l9 = ops::i64_eq(ops::i64_add(l6, 1i64), l1);
                            return Ok(l9);
                        } else {
                            l6 = ops::i64_add(l6, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_b716be86fba7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 3i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, 0i64, s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, 270i32) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l1)) != 0 {
                break 'blk_3;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l4, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l5 = s_i32_0;
            'blk_5: {
                if ops::i32_eq(l5, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l4, l1) != 0 {
                            l6 = 0i32;
                            return Ok(l6);
                        } else {
                        }
                    }
                } else {
                    'blk_7: {
                        if ops::i32_eq(l5, 271i32) != 0 {
                            l7 = ops::i64_eq(ops::i64_add(l4, 1i64), l1);
                            return Ok(l7);
                        } else {
                            'blk_8: {
                                if ops::i32_eq(l5, 270i32) != 0 {
                                    l8 = 0i32;
                                    return Ok(l8);
                                } else {
                                    l4 = ops::i64_add(l4, 1i64);
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l9 = 0i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_ef343691739d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    'blk_1: {
        if ops::i32_ge_u(l0, 647i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 1928i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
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
            l2 = 1i32;
            return Ok(l2);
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
            l3 = 1i32;
            return Ok(l3);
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
            l4 = 1i32;
            return Ok(l4);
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
            l5 = 1i32;
            return Ok(l5);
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
            l6 = 1i32;
            return Ok(l6);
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
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_99132d0baba5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            'blk_3: {
                if ops::i32_eq(l4, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l4, 247i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l5 = 248i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l4, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l4, 250i32);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l5 = 251i32;
                        } else {
                            l6 = l3;
                            return Ok(l6);
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l7 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                        break 'blk_7;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l8 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l8, 255i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 2239i32);
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l9 = ops::i64_add(l3, 1i64);
                            'blk_11: {
                                if ops::i32_eq(l8, 2239i32) != 0 {
                                    'blk_12: {
                                        if ops::i64_lt_u(l9, l2) != 0 {
                                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l9, s_i32_2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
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
                                    l3 = ops::i64_add(l3, 3i64);
                                } else {
                                    l3 = ops::i64_add(l3, 2i64);
                                }
                            }
                            'blk_14: {
                                if ops::i64_gt_u(l3, l2) != 0 {
                                    l3 = l2;
                                } else {
                                }
                            }
                        } else {
                            l3 = ops::i64_add(l3, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l8, l5) != 0 {
                                    l7 = 1i32;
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
                if ops::i32_eqz(l7) != 0 {
                    l10 = l3;
                    return Ok(l10);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l11 = l3;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_fa439deffdb7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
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
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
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
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 74i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 58i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 58i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l9, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l9, 56u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l9, 64u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l9, 72u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 73u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l1, l15, host)?;
    l16 = 1114372i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l18, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l25, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l25, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l25, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l25, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l25, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l19)?;
            ops::i32_store(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    l29 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l2) != 0 {
            l30 = 1114112i64;
            l31 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l32 = s_i32_2;
            ops::i64_store(vm, 0, l32, 0u32, l30)?;
            ops::i64_store(vm, 0, l32, 8u32, l31)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l29, l32, host)?;
            l33 = 1114374i64;
            l34 = 0i64;
            vm.deduct_1(host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_1;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l35, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l1, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
                    l37 = 1114376i64;
                    l38 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l39 = s_i32_1;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l39, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l41 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 41i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 41i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l46, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l46, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l46, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l46, 40u32, 7809649008907480096i64)?;
                    ops::i64_store(vm, 0, l46, 48u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l46, 56u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l46, host)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, l40)?;
                    ops::i32_store(vm, 0, l48, 4u32, l45)?;
                    ops::i32_store(vm, 0, l48, 8u32, l47)?;
                    l49 = l48;
                    return Ok(l49);
                } else {
                }
            }
            l50 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
            l51 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l36, 16u32)?;
            l52 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l50)?;
            ops::i32_store(vm, 0, l57, 4u32, l54)?;
            ops::i32_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            return Ok(l58);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 32i64, host)?;
    l59 = s_i32_0;
    l60 = l29;
    l61 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l60, l2)) != 0 {
                break 'blk_7;
            }
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l64 = s_i32_2;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l60, l64, host)?;
            l65 = s_i32_0;
            l66 = 1114373i64;
            l67 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l68 = s_i32_1;
            ops::i64_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l68, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l60 = ops::i64_add(l60, 1i64);
                    l61 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            l69 = 1116351i64;
            l70 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l71 = s_i32_1;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l71, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l72 = ops::i64_add(l60, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l72, l2) != 0 {
                            l73 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                            l75 = l74;
                            l76 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 63i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 47i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 47i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l79, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l79, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l79, 32u32, 8462580829199294752i64)?;
                            ops::i64_store(vm, 0, l79, 40u32, 6566369654500324463i64)?;
                            ops::i64_store(vm, 0, l79, 48u32, 2332133905960957043i64)?;
                            ops::i32_store8(vm, 0, l79, 56u32, 108i32)?;
                            ops::i32_store8(vm, 0, l79, 57u32, 105i32)?;
                            ops::i32_store8(vm, 0, l79, 58u32, 116i32)?;
                            ops::i32_store8(vm, 0, l79, 59u32, 101i32)?;
                            ops::i32_store8(vm, 0, l79, 60u32, 114i32)?;
                            ops::i32_store8(vm, 0, l79, 61u32, 97i32)?;
                            ops::i32_store8(vm, 0, l79, 62u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l79, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store(vm, 0, l81, 0u32, l73)?;
                            ops::i32_store(vm, 0, l81, 4u32, l78)?;
                            ops::i32_store(vm, 0, l81, 8u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                        }
                    }
                    l83 = 1114112i64;
                    l84 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l85 = s_i32_2;
                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l72, l85, host)?;
                    l86 = s_i32_0;
                    l87 = 1114367i64;
                    l88 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l89 = s_i32_1;
                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l86, l89, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l90 = ops::i64_add(l60, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l90, l2) != 0 {
                                    l91 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                    l93 = l92;
                                    l94 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store(vm, 0, l95, 0u32, l93)?;
                                    ops::i64_store(vm, 0, l95, 8u32, l94)?;
                                    l96 = l95;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 72i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 56i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 56i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l97, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l97, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l97, 32u32, 6998705354278400869i64)?;
                                    ops::i64_store(vm, 0, l97, 40u32, 2333783938056942694i64)?;
                                    ops::i64_store(vm, 0, l97, 48u32, 2336920843771392562i64)?;
                                    ops::i64_store(vm, 0, l97, 56u32, 6730469567299351387i64)?;
                                    ops::i64_store(vm, 0, l97, 64u32, 7809649008907480096i64)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l97, host)?;
                                    l98 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l99, 4u32, l96)?;
                                    ops::i32_store(vm, 0, l99, 8u32, l98)?;
                                    l100 = l99;
                                    return Ok(l100);
                                } else {
                                }
                            }
                            l101 = 1114112i64;
                            l102 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l103 = s_i32_3;
                            ops::i64_store(vm, 0, l103, 0u32, l101)?;
                            ops::i64_store(vm, 0, l103, 8u32, l102)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l90, l103, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, s_i32_1, host)?;
                            l60 = ops::i64_add(l90, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, l86, host)?;
                            l60 = ops::i64_add(l72, 1i64);
                        }
                    }
                } else {
                    l104 = 1114367i64;
                    l105 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l106 = s_i32_1;
                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l65, l106, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l107 = ops::i64_add(l60, 1i64);
                            'blk_15: {
                                if ops::i64_ge_u(l107, l2) != 0 {
                                    l108 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                                    ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                                    l110 = l109;
                                    l111 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, l110)?;
                                    ops::i64_store(vm, 0, l112, 8u32, l111)?;
                                    l113 = l112;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 58i32, host)?;
                                    l114 = s_i32_0;
                                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                                    ops::i32_store(vm, 0, l114, 4u32, 42i32)?;
                                    ops::i32_store(vm, 0, l114, 8u32, 42i32)?;
                                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l114, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l114, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l114, 32u32, 7575166106581824357i64)?;
                                    ops::i64_store(vm, 0, l114, 40u32, 7956016061203816558i64)?;
                                    ops::i64_store(vm, 0, l114, 48u32, 8243122689106009447i64)?;
                                    ops::i32_store8(vm, 0, l114, 56u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l114, 57u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l114, host)?;
                                    l115 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l116 = s_i32_0;
                                    ops::i32_store(vm, 0, l116, 0u32, l108)?;
                                    ops::i32_store(vm, 0, l116, 4u32, l113)?;
                                    ops::i32_store(vm, 0, l116, 8u32, l115)?;
                                    l117 = l116;
                                    return Ok(l117);
                                } else {
                                }
                            }
                            l118 = 1114112i64;
                            l119 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l120 = s_i32_3;
                            ops::i64_store(vm, 0, l120, 0u32, l118)?;
                            ops::i64_store(vm, 0, l120, 8u32, l119)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l107, l120, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, s_i32_1, host)?;
                            l60 = ops::i64_add(l107, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l59, l65, host)?;
                            l60 = ops::i64_add(l60, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_16: {
        if ops::i32_eqz(l61) != 0 {
            l121 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l122 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            l123 = l122;
            l124 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i32_store(vm, 0, l125, 0u32, l123)?;
            ops::i64_store(vm, 0, l125, 8u32, l124)?;
            l126 = l125;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l127, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l127, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l127, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l127, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l127, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l127, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l127, host)?;
            l128 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l129 = s_i32_0;
            ops::i32_store(vm, 0, l129, 0u32, l121)?;
            ops::i32_store(vm, 0, l129, 4u32, l126)?;
            ops::i32_store(vm, 0, l129, 8u32, l128)?;
            l130 = l129;
            return Ok(l130);
        } else {
        }
    }
    l131 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l59, host)?;
    l132 = s_i32_0;
    l133 = l60;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i32_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    l135 = l134;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l136 = s_i32_0;
    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
    l137 = l136;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, l131)?;
    ops::i32_store(vm, 0, l138, 4u32, l135)?;
    ops::i32_store(vm, 0, l138, 8u32, l137)?;
    l139 = l138;
    return Ok(l139);
    }

    #[inline(never)]
    pub fn f_ad5cdad4da24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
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
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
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
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l17, host)?;
    l18 = 1114753i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l20, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = 1i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l21)?;
            ops::i32_store(vm, 0, l31, 4u32, l28)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            return Ok(l32);
        } else {
        }
    }
    l33 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l33, l2) != 0 {
            l34 = 2i32;
            l35 = 0i64;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l38)?;
            ops::i64_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 65i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 49i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l42, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l42, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l42, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l42, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l42, 48u32, 8387498147775930738i64)?;
            ops::i64_store(vm, 0, l42, 56u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l42, 64u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l42, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l44 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l44, 0u32, l34)?;
            ops::i32_store(vm, 0, l44, 4u32, l41)?;
            ops::i32_store(vm, 0, l44, 8u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    l46 = 1114112i64;
    l47 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l48 = s_i32_2;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l33, l48, host)?;
    l49 = s_i32_0;
    l51 = 0i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l50 = l53;
    l54 = ops::i64_add(l33, 1i64);
    l55 = 1114367i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l57, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l58 = 1116351i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l60, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l61 = ops::i64_add(l33, 1i64);
            vm.deduct_1(host)?;
            'blk_6: {
                if ops::i64_ge_u(l61, l2) != 0 {
                    l62 = 2i32;
                    l63 = 0i64;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    l67 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l66)?;
                    ops::i64_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 71i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 55i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 55i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l70, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l70, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l70, 32u32, 2336646327311561327i64)?;
                    ops::i64_store(vm, 0, l70, 40u32, 7955925836843939185i64)?;
                    ops::i64_store(vm, 0, l70, 48u32, 2319692690148770848i64)?;
                    ops::i64_store(vm, 0, l70, 56u32, 7166182913848797552i64)?;
                    ops::i32_store8(vm, 0, l70, 64u32, 114i32)?;
                    ops::i32_store8(vm, 0, l70, 65u32, 105i32)?;
                    ops::i32_store8(vm, 0, l70, 66u32, 112i32)?;
                    ops::i32_store8(vm, 0, l70, 67u32, 116i32)?;
                    ops::i32_store8(vm, 0, l70, 68u32, 105i32)?;
                    ops::i32_store8(vm, 0, l70, 69u32, 111i32)?;
                    ops::i32_store8(vm, 0, l70, 70u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l70, host)?;
                    l71 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l62)?;
                    ops::i32_store(vm, 0, l72, 4u32, l69)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    return Ok(l73);
                } else {
                }
            }
            l74 = 1114112i64;
            l75 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l76 = s_i32_2;
            ops::i64_store(vm, 0, l76, 0u32, l74)?;
            ops::i64_store(vm, 0, l76, 8u32, l75)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l61, l76, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l50 = s_i32_0;
            l54 = ops::i64_add(l61, 1i64);
        } else {
            l77 = 1114315i64;
            vm.deduct_1(host)?;
            l78 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l79 = s_i32_1;
            ops::i64_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l79, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l80 = 1114728i64;
                    l81 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l82 = s_i32_1;
                    ops::i64_store(vm, 0, l82, 0u32, l80)?;
                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l49, l82, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l83 = 2i32;
                    l84 = 0i64;
                    l85 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    l87 = l86;
                    l88 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l89 = s_i32_0;
                    ops::i32_store(vm, 0, l89, 0u32, l87)?;
                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                    l90 = l89;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 76i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                    ops::i32_store(vm, 0, l91, 4u32, 60i32)?;
                    ops::i32_store(vm, 0, l91, 8u32, 60i32)?;
                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l91, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l91, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l91, 32u32, 8386033933479714916i64)?;
                    ops::i64_store(vm, 0, l91, 40u32, 7741533966928801135i64)?;
                    ops::i64_store(vm, 0, l91, 48u32, 7152877766753414757i64)?;
                    ops::i64_store(vm, 0, l91, 56u32, 7956013500293461536i64)?;
                    ops::i64_store(vm, 0, l91, 64u32, 8100131176265901151i64)?;
                    ops::i32_store8(vm, 0, l91, 72u32, 116i32)?;
                    ops::i32_store8(vm, 0, l91, 73u32, 105i32)?;
                    ops::i32_store8(vm, 0, l91, 74u32, 111i32)?;
                    ops::i32_store8(vm, 0, l91, 75u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l91, host)?;
                    l92 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store(vm, 0, l93, 0u32, l83)?;
                    ops::i32_store(vm, 0, l93, 4u32, l90)?;
                    ops::i32_store(vm, 0, l93, 8u32, l92)?;
                    l94 = l93;
                    return Ok(l94);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l49, host)?;
            l50 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l50, host)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l95 = 2i32;
            l96 = 0i64;
            l97 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l98 = s_i32_0;
            ops::i64_store(vm, 0, l98, 0u32, l96)?;
            ops::i64_store(vm, 0, l98, 8u32, l97)?;
            l99 = l98;
            l100 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l99)?;
            ops::i64_store(vm, 0, l101, 8u32, l100)?;
            l102 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 82i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
            ops::i32_store(vm, 0, l103, 4u32, 66i32)?;
            ops::i32_store(vm, 0, l103, 8u32, 66i32)?;
            ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l103, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l103, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l103, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l103, 40u32, 8389754633415958644i64)?;
            ops::i64_store(vm, 0, l103, 48u32, 4920499687727787552i64)?;
            ops::i64_store(vm, 0, l103, 56u32, 3900226421555882272i64)?;
            ops::i64_store(vm, 0, l103, 64u32, 7232620925712085300i64)?;
            ops::i64_store(vm, 0, l103, 72u32, 7598822069473866597i64)?;
            ops::i32_store8(vm, 0, l103, 80u32, 111i32)?;
            ops::i32_store8(vm, 0, l103, 81u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l103, host)?;
            l104 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, l95)?;
            ops::i32_store(vm, 0, l105, 4u32, l102)?;
            ops::i32_store(vm, 0, l105, 8u32, l104)?;
            l106 = l105;
            return Ok(l106);
        } else {
        }
    }
    l107 = 0i32;
    l108 = l50;
    l109 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l112 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l114 = s_i32_0;
    ops::i32_store(vm, 0, l114, 0u32, l107)?;
    ops::i32_store(vm, 0, l114, 4u32, l111)?;
    ops::i32_store(vm, 0, l114, 8u32, l113)?;
    l115 = l114;
    return Ok(l115);
    }

    #[inline(never)]
    pub fn f_7b0537c5e408(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l0, host)?;
    l4 = 1114315i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l7 = 1114367i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l9, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l10 = 1114728i64;
                    l11 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_1;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l12, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l13 = 1116351i64;
                            l14 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l15 = s_i32_1;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l15, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_5: {
                                        if l2 != 0 {
                                            l16 = 1114712i64;
                                            l17 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l18 = s_i32_1;
                                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, l18, host)?;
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
    'blk_6: {
        if s_i32_0 != 0 {
            l19 = 1114367i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l21, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    l22 = s_i32_0;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_63d63a138a99(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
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
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l4, host)?;
    l5 = s_i32_0;
    l6 = 1114367i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l8, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l9 = 1116351i64;
            l10 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_1;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l11, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = ops::i64_add(l1, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l13 = 1114112i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    l17 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l18 = ops::i64_extend_i32_u(s_i32_0);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, l16)?;
                    ops::i32_store8(vm, 0, l19, 4u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    l20 = l19;
                    return Ok(l20);
                } else {
                }
            }
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l12, l23, host)?;
            l24 = s_i32_0;
            l25 = 1116351i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l27, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l28 = 1114367i64;
                    l29 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l30 = s_i32_1;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l24, l30, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l31 = ops::i64_add(l1, 2i64);
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_6: {
                        if ops::i64_ge_u(l31, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l32 = 1114112i64;
                            l33 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            l36 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                            l37 = ops::i64_extend_i32_u(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, l35)?;
                            ops::i32_store8(vm, 0, l38, 4u32, l36)?;
                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                            l39 = l38;
                            return Ok(l39);
                        } else {
                        }
                    }
                    l40 = 1114112i64;
                    l41 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l42 = s_i32_2;
                    ops::i64_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l31, l42, host)?;
                    l43 = s_i32_0;
                    l44 = 1i32;
                    l45 = ops::i64_add(l31, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store(vm, 0, l46, 0u32, l43)?;
                    ops::i32_store8(vm, 0, l46, 4u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    return Ok(l47);
                } else {
                }
            }
            l48 = l24;
            l49 = 1i32;
            l50 = ops::i64_add(l12, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l48)?;
            ops::i32_store8(vm, 0, l51, 4u32, l49)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            return Ok(l52);
        } else {
        }
    }
    l53 = l5;
    l54 = 0i32;
    l55 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, l53)?;
    ops::i32_store8(vm, 0, l56, 4u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    l57 = l56;
    return Ok(l57);
    }

}
