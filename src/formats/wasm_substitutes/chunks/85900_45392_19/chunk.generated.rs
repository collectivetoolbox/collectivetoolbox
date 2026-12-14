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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_19`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_f667f6617623(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l44: i64 = 0i64;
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
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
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
    let mut l146: i64 = 0i64;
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
    let mut l245: i64 = 0i64;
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
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i64 = 0i64;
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
    let mut l341: i64 = 0i64;
    let mut l342: i64 = 0i64;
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
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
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
    let mut l391: i64 = 0i64;
    let mut l392: i64 = 0i64;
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
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i64 = 0i64;
    let mut l421: i64 = 0i64;
    let mut l422: i64 = 0i64;
    let mut l423: i64 = 0i64;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i64 = 0i64;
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
    let mut l444: i64 = 0i64;
    let mut l445: i64 = 0i64;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i64 = 0i64;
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
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i64 = 0i64;
    let mut l475: i64 = 0i64;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i64 = 0i64;
    let mut l483: i64 = 0i64;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i64 = 0i64;
    let mut l492: i64 = 0i64;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i64 = 0i64;
    let mut l502: i64 = 0i64;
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
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i64 = 0i64;
    let mut l564: i64 = 0i64;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i64 = 0i64;
    let mut l574: i64 = 0i64;
    let mut l575: i32 = 0i32;
    let mut l576: i32 = 0i32;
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
    let mut l591: i64 = 0i64;
    let mut l592: i64 = 0i64;
    let mut l593: i32 = 0i32;
    let mut l594: i32 = 0i32;
    let mut l595: i32 = 0i32;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut l605: i32 = 0i32;
    let mut l606: i32 = 0i32;
    let mut l607: i32 = 0i32;
    let mut l608: i32 = 0i32;
    let mut l609: i32 = 0i32;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i32 = 0i32;
    let mut l613: i32 = 0i32;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i64 = 0i64;
    let mut l617: i64 = 0i64;
    let mut l618: i32 = 0i32;
    let mut l619: i32 = 0i32;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i32 = 0i32;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i64 = 0i64;
    let mut l626: i64 = 0i64;
    let mut l627: i32 = 0i32;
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
    let mut l638: i64 = 0i64;
    let mut l639: i64 = 0i64;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i32 = 0i32;
    let mut l647: i64 = 0i64;
    let mut l648: i64 = 0i64;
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
    let mut l660: i64 = 0i64;
    let mut l661: i64 = 0i64;
    let mut l662: i32 = 0i32;
    let mut l663: i32 = 0i32;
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
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i32 = 0i32;
    let mut l681: i32 = 0i32;
    let mut l682: i32 = 0i32;
    let mut l683: i64 = 0i64;
    let mut l684: i32 = 0i32;
    let mut l685: i32 = 0i32;
    let mut l686: i32 = 0i32;
    let mut l687: i32 = 0i32;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i32 = 0i32;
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
    let mut l709: i64 = 0i64;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i32 = 0i32;
    let mut l721: i32 = 0i32;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i64 = 0i64;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i32 = 0i32;
    let mut l735: i32 = 0i32;
    let mut l736: i32 = 0i32;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i32 = 0i32;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i64 = 0i64;
    let mut l745: i32 = 0i32;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i32 = 0i32;
    let mut l749: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l4, s_i32_1) != 0 {
            l5 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            l6 = s_i32_0;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l4, s_i32_1) != 0 {
                    l5 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l6 = s_i32_0;
                } else {
                    l7 = 0i32;
                    l8 = 0i32;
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
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l8)?;
                    ops::i32_store(vm, 0, l20, 4u32, l13)?;
                    ops::i32_store(vm, 0, l20, 8u32, l15)?;
                    ops::i32_store(vm, 0, l20, 12u32, l17)?;
                    ops::i32_store(vm, 0, l20, 16u32, l19)?;
                    l21 = l20;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    l25 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store8(vm, 0, l26, 0u32, l7)?;
                    ops::i32_store(vm, 0, l26, 4u32, l24)?;
                    ops::i32_store8(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l27);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l1, 1i64), l2, host)?;
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l29 = 0i32;
            l30 = 0i32;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l40 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l30)?;
            ops::i32_store(vm, 0, l42, 4u32, l35)?;
            ops::i32_store(vm, 0, l42, 8u32, l37)?;
            ops::i32_store(vm, 0, l42, 12u32, l39)?;
            ops::i32_store(vm, 0, l42, 16u32, l41)?;
            l43 = l42;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 8u32)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l29)?;
            ops::i32_store(vm, 0, l48, 4u32, l46)?;
            ops::i32_store8(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l49);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
    l50 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l50, 8u32)?;
    l51 = s_i64_0;
    l53 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l56 = s_i32_0;
    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
    ops::i32_store(vm, 0, l56, 4u32, l55)?;
    l52 = l56;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l51 = ops::i64_add(l51, 1i64);
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l51, 1i64), host)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l58 = 0i32;
                            l59 = 0i32;
                            l60 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l61, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l60)?;
                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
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
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store8(vm, 0, l71, 0u32, l59)?;
                            ops::i32_store(vm, 0, l71, 4u32, l64)?;
                            ops::i32_store(vm, 0, l71, 8u32, l66)?;
                            ops::i32_store(vm, 0, l71, 12u32, l68)?;
                            ops::i32_store(vm, 0, l71, 16u32, l70)?;
                            l72 = l71;
                            l73 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l74 = s_i32_0;
                            ops::i32_store(vm, 0, l74, 0u32, l72)?;
                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                            l75 = l74;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 8u32)?;
                            l76 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l77 = s_i32_0;
                            ops::i32_store8(vm, 0, l77, 0u32, l58)?;
                            ops::i32_store(vm, 0, l77, 4u32, l75)?;
                            ops::i32_store8(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l78);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    l79 = s_i32_0;
                    l80 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l82, 4u32, l81)?;
                    l52 = l82;
                    s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                    l51 = s_i64_0;
                } else {
                    l83 = 0i32;
                    l84 = 0i32;
                    l85 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l86 = s_i32_0;
                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                    ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                    l87 = l86;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l85)?;
                    ops::i32_store(vm, 0, l88, 4u32, l87)?;
                    l89 = l88;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    l91 = l90;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l92 = s_i32_0;
                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                    l93 = l92;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l94 = s_i32_0;
                    ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                    ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                    l95 = l94;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store8(vm, 0, l96, 0u32, l84)?;
                    ops::i32_store(vm, 0, l96, 4u32, l89)?;
                    ops::i32_store(vm, 0, l96, 8u32, l91)?;
                    ops::i32_store(vm, 0, l96, 12u32, l93)?;
                    ops::i32_store(vm, 0, l96, 16u32, l95)?;
                    l97 = l96;
                    l98 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, l97)?;
                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    l101 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store8(vm, 0, l102, 0u32, l83)?;
                    ops::i32_store(vm, 0, l102, 4u32, l100)?;
                    ops::i32_store8(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l103);
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l104 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    l105 = l106;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l107 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l51, l107)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, l51, l2, host)?;
            l108 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l108, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l109 = 0i32;
                    l110 = 0i32;
                    l111 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l112 = s_i32_0;
                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                    l113 = l112;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store8(vm, 0, l114, 0u32, l111)?;
                    ops::i32_store(vm, 0, l114, 4u32, l113)?;
                    l115 = l114;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    l117 = l116;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    l121 = l120;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store8(vm, 0, l122, 0u32, l110)?;
                    ops::i32_store(vm, 0, l122, 4u32, l115)?;
                    ops::i32_store(vm, 0, l122, 8u32, l117)?;
                    ops::i32_store(vm, 0, l122, 12u32, l119)?;
                    ops::i32_store(vm, 0, l122, 16u32, l121)?;
                    l123 = l122;
                    l124 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store(vm, 0, l125, 0u32, l123)?;
                    ops::i64_store(vm, 0, l125, 8u32, l124)?;
                    l126 = l125;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l108, 8u32)?;
                    l127 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l128 = s_i32_0;
                    ops::i32_store8(vm, 0, l128, 0u32, l109)?;
                    ops::i32_store(vm, 0, l128, 4u32, l126)?;
                    ops::i32_store8(vm, 0, l128, 8u32, l127)?;
                    l129 = l128;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l129);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l108, 4u32)?;
            l130 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l130, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l105, s_i32_1, host)?;
            l105 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l130, 8u32)?;
            l51 = s_i64_0;
            'blk_10: {
                if ops::i64_ge_u(l51, l107) != 0 {
                    l131 = 0i32;
                    l132 = 0i32;
                    l133 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l134 = s_i32_0;
                    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
                    ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
                    l135 = l134;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l136 = s_i32_0;
                    ops::i32_store8(vm, 0, l136, 0u32, l133)?;
                    ops::i32_store(vm, 0, l136, 4u32, l135)?;
                    l137 = l136;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l138 = s_i32_0;
                    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
                    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
                    l139 = l138;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l140 = s_i32_0;
                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                    l141 = l140;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l142 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    l143 = l142;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l144 = s_i32_0;
                    ops::i32_store8(vm, 0, l144, 0u32, l132)?;
                    ops::i32_store(vm, 0, l144, 4u32, l137)?;
                    ops::i32_store(vm, 0, l144, 8u32, l139)?;
                    ops::i32_store(vm, 0, l144, 12u32, l141)?;
                    ops::i32_store(vm, 0, l144, 16u32, l143)?;
                    l145 = l144;
                    l146 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l147 = s_i32_0;
                    ops::i32_store(vm, 0, l147, 0u32, l145)?;
                    ops::i64_store(vm, 0, l147, 8u32, l146)?;
                    l148 = l147;
                    l149 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store8(vm, 0, l150, 0u32, l131)?;
                    ops::i32_store(vm, 0, l150, 4u32, l148)?;
                    ops::i32_store8(vm, 0, l150, 8u32, l149)?;
                    l151 = l150;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l151);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_11: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    break 'blk_7;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l2, l51, host)?;
            l152 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l51, 1i64), host)?;
            l153 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l154 = 0i32;
                    l155 = 0i32;
                    l156 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l157 = s_i32_0;
                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                    l158 = l157;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l159 = s_i32_0;
                    ops::i32_store8(vm, 0, l159, 0u32, l156)?;
                    ops::i32_store(vm, 0, l159, 4u32, l158)?;
                    l160 = l159;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l161 = s_i32_0;
                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                    ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                    l162 = l161;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l163 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    l164 = l163;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l165 = s_i32_0;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    l166 = l165;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l167 = s_i32_0;
                    ops::i32_store8(vm, 0, l167, 0u32, l155)?;
                    ops::i32_store(vm, 0, l167, 4u32, l160)?;
                    ops::i32_store(vm, 0, l167, 8u32, l162)?;
                    ops::i32_store(vm, 0, l167, 12u32, l164)?;
                    ops::i32_store(vm, 0, l167, 16u32, l166)?;
                    l168 = l167;
                    l169 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store(vm, 0, l170, 0u32, l168)?;
                    ops::i64_store(vm, 0, l170, 8u32, l169)?;
                    l171 = l170;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l153, 8u32)?;
                    l172 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l173 = s_i32_0;
                    ops::i32_store8(vm, 0, l173, 0u32, l154)?;
                    ops::i32_store(vm, 0, l173, 4u32, l171)?;
                    ops::i32_store8(vm, 0, l173, 8u32, l172)?;
                    l174 = l173;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l174);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l153, 4u32)?;
            l175 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l175, 8u32)?;
            l51 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
            l176 = s_i32_0;
            l177 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    'blk_15: {
                        if ops::i64_lt_u(l51, l107) != 0 {
                            s_i32_0 = ops::i32_eqz(l177);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
                    l178 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    'blk_16: {
                        if ops::i32_eq(l178, s_i32_1) != 0 {
                            l51 = ops::i64_add(l51, 1i64);
                            l177 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_17: {
                                if ops::i32_ne(l178, s_i32_1) != 0 {
                                    l179 = 0i32;
                                    l180 = 0i32;
                                    l181 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l182 = s_i32_0;
                                    ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                                    ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                                    l183 = l182;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l184 = s_i32_0;
                                    ops::i32_store8(vm, 0, l184, 0u32, l181)?;
                                    ops::i32_store(vm, 0, l184, 4u32, l183)?;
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
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l190 = s_i32_0;
                                    ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                                    ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                                    l191 = l190;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l192 = s_i32_0;
                                    ops::i32_store8(vm, 0, l192, 0u32, l180)?;
                                    ops::i32_store(vm, 0, l192, 4u32, l185)?;
                                    ops::i32_store(vm, 0, l192, 8u32, l187)?;
                                    ops::i32_store(vm, 0, l192, 12u32, l189)?;
                                    ops::i32_store(vm, 0, l192, 16u32, l191)?;
                                    l193 = l192;
                                    l194 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l195 = s_i32_0;
                                    ops::i32_store(vm, 0, l195, 0u32, l193)?;
                                    ops::i64_store(vm, 0, l195, 8u32, l194)?;
                                    l196 = l195;
                                    l197 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l198 = s_i32_0;
                                    ops::i32_store8(vm, 0, l198, 0u32, l179)?;
                                    ops::i32_store(vm, 0, l198, 4u32, l196)?;
                                    ops::i32_store8(vm, 0, l198, 8u32, l197)?;
                                    l199 = l198;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l199);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l2, ops::i64_add(l51, 1i64), host)?;
                            l200 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l51, 1i64), host)?;
                            l201 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l201, 0u32)?;
                            'blk_18: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l202 = 0i32;
                                    l203 = 0i32;
                                    l204 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l205 = s_i32_0;
                                    ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                                    ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                                    l206 = l205;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l207 = s_i32_0;
                                    ops::i32_store8(vm, 0, l207, 0u32, l204)?;
                                    ops::i32_store(vm, 0, l207, 4u32, l206)?;
                                    l208 = l207;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l209 = s_i32_0;
                                    ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
                                    ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
                                    l210 = l209;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l211 = s_i32_0;
                                    ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
                                    ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    l212 = l211;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l213 = s_i32_0;
                                    ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
                                    ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
                                    l214 = l213;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l215 = s_i32_0;
                                    ops::i32_store8(vm, 0, l215, 0u32, l203)?;
                                    ops::i32_store(vm, 0, l215, 4u32, l208)?;
                                    ops::i32_store(vm, 0, l215, 8u32, l210)?;
                                    ops::i32_store(vm, 0, l215, 12u32, l212)?;
                                    ops::i32_store(vm, 0, l215, 16u32, l214)?;
                                    l216 = l215;
                                    l217 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l218 = s_i32_0;
                                    ops::i32_store(vm, 0, l218, 0u32, l216)?;
                                    ops::i64_store(vm, 0, l218, 8u32, l217)?;
                                    l219 = l218;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l201, 8u32)?;
                                    l220 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l221 = s_i32_0;
                                    ops::i32_store8(vm, 0, l221, 0u32, l202)?;
                                    ops::i32_store(vm, 0, l221, 4u32, l219)?;
                                    ops::i32_store8(vm, 0, l221, 8u32, l220)?;
                                    l222 = l221;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l222);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l201, 4u32)?;
                            l223 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l223, 8u32)?;
                            l51 = s_i64_0;
                            l225 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l226 = s_i32_0;
                            ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
                            ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
                            l227 = l226;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l228 = s_i32_0;
                            ops::i32_store8(vm, 0, l228, 0u32, l225)?;
                            ops::i32_store(vm, 0, l228, 4u32, l227)?;
                            l224 = l228;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                            'blk_19: {
                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                    l51 = ops::i64_add(l51, 1i64);
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l51, host)?;
                                    l229 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l229, 0u32)?;
                                    'blk_20: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            l230 = 0i32;
                                            l231 = 0i32;
                                            l232 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l233 = s_i32_0;
                                            ops::i32_store(vm, 0, l233, 0u32, ops::i32_add(l233, 16i32))?;
                                            ops::i32_store(vm, 0, l233, 4u32, 0i32)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l233, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l233, 12u32, 1i32)?;
                                            l234 = l233;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l235 = s_i32_0;
                                            ops::i32_store8(vm, 0, l235, 0u32, l232)?;
                                            ops::i32_store(vm, 0, l235, 4u32, l234)?;
                                            l236 = l235;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l237 = s_i32_0;
                                            ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
                                            ops::i32_store(vm, 0, l237, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l237, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
                                            l238 = l237;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l239 = s_i32_0;
                                            ops::i32_store(vm, 0, l239, 0u32, ops::i32_add(l239, 16i32))?;
                                            ops::i32_store(vm, 0, l239, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l239, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l239, 12u32, 1i32)?;
                                            l240 = l239;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l241 = s_i32_0;
                                            ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                                            ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                                            l242 = l241;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                            l243 = s_i32_0;
                                            ops::i32_store8(vm, 0, l243, 0u32, l231)?;
                                            ops::i32_store(vm, 0, l243, 4u32, l236)?;
                                            ops::i32_store(vm, 0, l243, 8u32, l238)?;
                                            ops::i32_store(vm, 0, l243, 12u32, l240)?;
                                            ops::i32_store(vm, 0, l243, 16u32, l242)?;
                                            l244 = l243;
                                            l245 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l246 = s_i32_0;
                                            ops::i32_store(vm, 0, l246, 0u32, l244)?;
                                            ops::i64_store(vm, 0, l246, 8u32, l245)?;
                                            l247 = l246;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l229, 8u32)?;
                                            l248 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l249 = s_i32_0;
                                            ops::i32_store8(vm, 0, l249, 0u32, l230)?;
                                            ops::i32_store(vm, 0, l249, 4u32, l247)?;
                                            ops::i32_store8(vm, 0, l249, 8u32, l248)?;
                                            l250 = l249;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l250);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l229, 4u32)?;
                                    l251 = s_i32_0;
                                    l252 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                                    l253 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l254 = s_i32_0;
                                    ops::i32_store8(vm, 0, l254, 0u32, l252)?;
                                    ops::i32_store(vm, 0, l254, 4u32, l253)?;
                                    l224 = l254;
                                    vm.deduct_1(host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l251, 8u32)?;
                                    l51 = s_i64_0;
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l223, 0u32)?;
                            l255 = s_i32_1;
                            l256 = l224;
                            l257 = l200;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l258 = s_i32_1;
                            ops::i32_store(vm, 0, l258, 0u32, l255)?;
                            ops::i32_store(vm, 0, l258, 4u32, l256)?;
                            ops::i32_store(vm, 0, l258, 8u32, l257)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l176, l258, host)?;
                        }
                    }
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            'blk_21: {
                if ops::i32_eqz(l177) != 0 {
                    l259 = 0i32;
                    l260 = 0i32;
                    l261 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l262 = s_i32_0;
                    ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                    ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                    l263 = l262;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l264 = s_i32_0;
                    ops::i32_store8(vm, 0, l264, 0u32, l261)?;
                    ops::i32_store(vm, 0, l264, 4u32, l263)?;
                    l265 = l264;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l266 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                    ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                    l267 = l266;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l268 = s_i32_0;
                    ops::i32_store(vm, 0, l268, 0u32, ops::i32_add(l268, 16i32))?;
                    ops::i32_store(vm, 0, l268, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l268, 12u32, 1i32)?;
                    l269 = l268;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l270 = s_i32_0;
                    ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                    ops::i32_store(vm, 0, l270, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                    l271 = l270;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l272 = s_i32_0;
                    ops::i32_store8(vm, 0, l272, 0u32, l260)?;
                    ops::i32_store(vm, 0, l272, 4u32, l265)?;
                    ops::i32_store(vm, 0, l272, 8u32, l267)?;
                    ops::i32_store(vm, 0, l272, 12u32, l269)?;
                    ops::i32_store(vm, 0, l272, 16u32, l271)?;
                    l273 = l272;
                    l274 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l275 = s_i32_0;
                    ops::i32_store(vm, 0, l275, 0u32, l273)?;
                    ops::i64_store(vm, 0, l275, 8u32, l274)?;
                    l276 = l275;
                    l277 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l278 = s_i32_0;
                    ops::i32_store8(vm, 0, l278, 0u32, l259)?;
                    ops::i32_store(vm, 0, l278, 4u32, l276)?;
                    ops::i32_store8(vm, 0, l278, 8u32, l277)?;
                    l279 = l278;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l279);
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l175, 0u32)?;
            l280 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l176, host)?;
            l281 = s_i32_1;
            l282 = l105;
            l283 = l152;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l284 = s_i32_1;
            ops::i32_store(vm, 0, l284, 0u32, l280)?;
            ops::i32_store(vm, 0, l284, 4u32, l281)?;
            ops::i32_store(vm, 0, l284, 8u32, l282)?;
            ops::i32_store(vm, 0, l284, 12u32, l283)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l104, l284, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l285 = s_i32_0;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            l105 = l285;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l286 = s_i32_0;
    l287 = 0i32;
    'blk_22: {
        'blk_23: loop {
            vm.deduct_1(host)?;
            'blk_24: {
                if ops::i64_lt_u(l51, l107) != 0 {
                    s_i32_0 = ops::i32_eqz(l287);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_22;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, l51, l2, host)?;
            l288 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l288, 0u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l289 = 0i32;
                    l290 = 0i32;
                    l291 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l292 = s_i32_0;
                    ops::i32_store(vm, 0, l292, 0u32, ops::i32_add(l292, 16i32))?;
                    ops::i32_store(vm, 0, l292, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l292, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l292, 12u32, 1i32)?;
                    l293 = l292;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l294 = s_i32_0;
                    ops::i32_store8(vm, 0, l294, 0u32, l291)?;
                    ops::i32_store(vm, 0, l294, 4u32, l293)?;
                    l295 = l294;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l296 = s_i32_0;
                    ops::i32_store(vm, 0, l296, 0u32, ops::i32_add(l296, 16i32))?;
                    ops::i32_store(vm, 0, l296, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l296, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l296, 12u32, 1i32)?;
                    l297 = l296;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l298 = s_i32_0;
                    ops::i32_store(vm, 0, l298, 0u32, ops::i32_add(l298, 16i32))?;
                    ops::i32_store(vm, 0, l298, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l298, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l298, 12u32, 1i32)?;
                    l299 = l298;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l300 = s_i32_0;
                    ops::i32_store(vm, 0, l300, 0u32, ops::i32_add(l300, 16i32))?;
                    ops::i32_store(vm, 0, l300, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l300, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l300, 12u32, 1i32)?;
                    l301 = l300;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l302 = s_i32_0;
                    ops::i32_store8(vm, 0, l302, 0u32, l290)?;
                    ops::i32_store(vm, 0, l302, 4u32, l295)?;
                    ops::i32_store(vm, 0, l302, 8u32, l297)?;
                    ops::i32_store(vm, 0, l302, 12u32, l299)?;
                    ops::i32_store(vm, 0, l302, 16u32, l301)?;
                    l303 = l302;
                    l304 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l305 = s_i32_0;
                    ops::i32_store(vm, 0, l305, 0u32, l303)?;
                    ops::i64_store(vm, 0, l305, 8u32, l304)?;
                    l306 = l305;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l288, 8u32)?;
                    l307 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l308 = s_i32_0;
                    ops::i32_store8(vm, 0, l308, 0u32, l289)?;
                    ops::i32_store(vm, 0, l308, 4u32, l306)?;
                    ops::i32_store8(vm, 0, l308, 8u32, l307)?;
                    l309 = l308;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l309);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l288, 4u32)?;
            l310 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l310, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l105, s_i32_1, host)?;
            l105 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l310, 8u32)?;
            l51 = s_i64_0;
            'blk_26: {
                if ops::i64_ge_u(l51, l107) != 0 {
                    l311 = 0i32;
                    l312 = 0i32;
                    l313 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l314 = s_i32_0;
                    ops::i32_store(vm, 0, l314, 0u32, ops::i32_add(l314, 16i32))?;
                    ops::i32_store(vm, 0, l314, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l314, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l314, 12u32, 1i32)?;
                    l315 = l314;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l316 = s_i32_0;
                    ops::i32_store8(vm, 0, l316, 0u32, l313)?;
                    ops::i32_store(vm, 0, l316, 4u32, l315)?;
                    l317 = l316;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l318 = s_i32_0;
                    ops::i32_store(vm, 0, l318, 0u32, ops::i32_add(l318, 16i32))?;
                    ops::i32_store(vm, 0, l318, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l318, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l318, 12u32, 1i32)?;
                    l319 = l318;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l320 = s_i32_0;
                    ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
                    ops::i32_store(vm, 0, l320, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l320, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
                    l321 = l320;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l322 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l322, 0u32, ops::i32_add(l322, 16i32))?;
                    ops::i32_store(vm, 0, l322, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l322, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l322, 12u32, 1i32)?;
                    l323 = l322;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l324 = s_i32_0;
                    ops::i32_store8(vm, 0, l324, 0u32, l312)?;
                    ops::i32_store(vm, 0, l324, 4u32, l317)?;
                    ops::i32_store(vm, 0, l324, 8u32, l319)?;
                    ops::i32_store(vm, 0, l324, 12u32, l321)?;
                    ops::i32_store(vm, 0, l324, 16u32, l323)?;
                    l325 = l324;
                    l326 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l327 = s_i32_0;
                    ops::i32_store(vm, 0, l327, 0u32, l325)?;
                    ops::i64_store(vm, 0, l327, 8u32, l326)?;
                    l328 = l327;
                    l329 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l330 = s_i32_0;
                    ops::i32_store8(vm, 0, l330, 0u32, l311)?;
                    ops::i32_store(vm, 0, l330, 4u32, l328)?;
                    ops::i32_store8(vm, 0, l330, 8u32, l329)?;
                    l331 = l330;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l331);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l51, host)?;
            'blk_27: {
                if ops::i32_eq(s_i32_0, l6) != 0 {
                    l51 = ops::i64_add(l51, 1i64);
                    l332 = l105;
                    s_i32_0 = ops::i32_load(vm, 0, l332, 0u32)?;
                    l333 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l332, 4u32)?;
                    l334 = s_i32_0;
                    l335 = 0i32;
                    'blk_28: {
                        'blk_29: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l335, l334) != 0 {
                                break 'blk_28;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l333, ops::i32_mul(l335, 4i32)), 0u32)?;
                            l336 = s_i32_0;
                            'blk_30: {
                                l337 = 3i32;
                                l338 = 0i32;
                                l339 = 0i32;
                                l340 = 0i32;
                                l341 = 0i64;
                                l342 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l343 = s_i32_1;
                                ops::i64_store(vm, 0, l343, 0u32, l341)?;
                                ops::i64_store(vm, 0, l343, 8u32, l342)?;
                                l344 = l343;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l345 = s_i32_1;
                                ops::i32_store8(vm, 0, l345, 0u32, l340)?;
                                ops::i32_store(vm, 0, l345, 4u32, l344)?;
                                l346 = l345;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l347 = s_i32_1;
                                ops::i32_store(vm, 0, l347, 0u32, ops::i32_add(l347, 16i32))?;
                                ops::i32_store(vm, 0, l347, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l347, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l347, 12u32, 1i32)?;
                                l348 = l347;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l349 = s_i32_1;
                                ops::i32_store(vm, 0, l349, 0u32, ops::i32_add(l349, 16i32))?;
                                ops::i32_store(vm, 0, l349, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l349, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l349, 12u32, 1i32)?;
                                l350 = l349;
                                l351 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l352 = s_i32_1;
                                ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
                                ops::i32_store(vm, 0, l352, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l352, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
                                l353 = l352;
                                l354 = 0i64;
                                l355 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l356 = s_i32_1;
                                ops::i64_store(vm, 0, l356, 0u32, l354)?;
                                ops::i64_store(vm, 0, l356, 8u32, l355)?;
                                l357 = l356;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                l358 = s_i32_1;
                                ops::i32_store8(vm, 0, l358, 0u32, l338)?;
                                ops::i32_store8(vm, 0, l358, 1u32, l339)?;
                                ops::i32_store(vm, 0, l358, 4u32, l346)?;
                                ops::i32_store(vm, 0, l358, 8u32, l348)?;
                                ops::i32_store(vm, 0, l358, 12u32, l350)?;
                                ops::i32_store8(vm, 0, l358, 16u32, l351)?;
                                ops::i32_store(vm, 0, l358, 20u32, l353)?;
                                ops::i32_store(vm, 0, l358, 24u32, l357)?;
                                l359 = l358;
                                l360 = 0i32;
                                l361 = 0i32;
                                l362 = 0i32;
                                l363 = 0i64;
                                l364 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l365 = s_i32_1;
                                ops::i64_store(vm, 0, l365, 0u32, l363)?;
                                ops::i64_store(vm, 0, l365, 8u32, l364)?;
                                l366 = l365;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l367 = s_i32_1;
                                ops::i32_store8(vm, 0, l367, 0u32, l362)?;
                                ops::i32_store(vm, 0, l367, 4u32, l366)?;
                                l368 = l367;
                                l369 = 0i32;
                                l370 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l371 = s_i32_1;
                                ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
                                ops::i32_store(vm, 0, l371, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l371, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
                                l372 = l371;
                                l373 = 0i64;
                                l374 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l375 = s_i32_1;
                                ops::i64_store(vm, 0, l375, 0u32, l373)?;
                                ops::i64_store(vm, 0, l375, 8u32, l374)?;
                                l376 = l375;
                                l377 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l378 = s_i32_1;
                                ops::i32_store(vm, 0, l378, 0u32, ops::i32_add(l378, 16i32))?;
                                ops::i32_store(vm, 0, l378, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l378, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l378, 12u32, 1i32)?;
                                l379 = l378;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l380 = s_i32_1;
                                ops::i32_store8(vm, 0, l380, 0u32, l377)?;
                                ops::i32_store(vm, 0, l380, 4u32, l379)?;
                                l381 = l380;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l382 = s_i32_1;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l382, 0u32, ops::i32_add(l382, 16i32))?;
                                ops::i32_store(vm, 0, l382, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l382, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l382, 12u32, 1i32)?;
                                l383 = l382;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l384 = s_i32_1;
                                ops::i32_store(vm, 0, l384, 0u32, l381)?;
                                ops::i32_store(vm, 0, l384, 4u32, l383)?;
                                l385 = l384;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l386 = s_i32_1;
                                ops::i32_store(vm, 0, l386, 0u32, l370)?;
                                ops::i32_store(vm, 0, l386, 4u32, l372)?;
                                ops::i32_store(vm, 0, l386, 8u32, l376)?;
                                ops::i32_store(vm, 0, l386, 12u32, l385)?;
                                l387 = l386;
                                l388 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l389 = s_i32_1;
                                ops::i32_store(vm, 0, l389, 0u32, ops::i32_add(l389, 16i32))?;
                                ops::i32_store(vm, 0, l389, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l389, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l389, 12u32, 1i32)?;
                                l390 = l389;
                                l391 = 0i64;
                                l392 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l393 = s_i32_1;
                                ops::i64_store(vm, 0, l393, 0u32, l391)?;
                                ops::i64_store(vm, 0, l393, 8u32, l392)?;
                                l394 = l393;
                                l395 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l396 = s_i32_1;
                                ops::i32_store(vm, 0, l396, 0u32, ops::i32_add(l396, 16i32))?;
                                ops::i32_store(vm, 0, l396, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l396, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l396, 12u32, 1i32)?;
                                l397 = l396;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l398 = s_i32_1;
                                ops::i32_store8(vm, 0, l398, 0u32, l395)?;
                                ops::i32_store(vm, 0, l398, 4u32, l397)?;
                                l399 = l398;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l400 = s_i32_1;
                                ops::i32_store(vm, 0, l400, 0u32, ops::i32_add(l400, 16i32))?;
                                ops::i32_store(vm, 0, l400, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l400, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l400, 12u32, 1i32)?;
                                l401 = l400;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l402 = s_i32_1;
                                ops::i32_store(vm, 0, l402, 0u32, l399)?;
                                ops::i32_store(vm, 0, l402, 4u32, l401)?;
                                l403 = l402;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l404 = s_i32_1;
                                ops::i32_store(vm, 0, l404, 0u32, l388)?;
                                ops::i32_store(vm, 0, l404, 4u32, l390)?;
                                ops::i32_store(vm, 0, l404, 8u32, l394)?;
                                ops::i32_store(vm, 0, l404, 12u32, l403)?;
                                l405 = l404;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l406 = s_i32_1;
                                ops::i32_store(vm, 0, l406, 0u32, l369)?;
                                ops::i32_store(vm, 0, l406, 4u32, l387)?;
                                ops::i32_store(vm, 0, l406, 8u32, l405)?;
                                l407 = l406;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l408 = s_i32_1;
                                ops::i32_store(vm, 0, l408, 0u32, ops::i32_add(l408, 16i32))?;
                                ops::i32_store(vm, 0, l408, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l408, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l408, 12u32, 1i32)?;
                                l409 = l408;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l410 = s_i32_1;
                                ops::i32_store(vm, 0, l410, 0u32, l407)?;
                                ops::i32_store(vm, 0, l410, 4u32, l409)?;
                                l411 = l410;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l412 = s_i32_1;
                                ops::i32_store(vm, 0, l412, 0u32, ops::i32_add(l412, 16i32))?;
                                ops::i32_store(vm, 0, l412, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l412, 12u32, 1i32)?;
                                l413 = l412;
                                l414 = 0i32;
                                l415 = 0i32;
                                l416 = 0i32;
                                l417 = 0i32;
                                l418 = 0i32;
                                l419 = 0i32;
                                l420 = 0i64;
                                l421 = 0i64;
                                l422 = 0i64;
                                l423 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l424 = s_i32_1;
                                ops::i64_store(vm, 0, l424, 0u32, l422)?;
                                ops::i64_store(vm, 0, l424, 8u32, l423)?;
                                l425 = l424;
                                l426 = 0i64;
                                l427 = 0i64;
                                vm.deduct_1(host)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l428 = s_i32_1;
                                ops::i64_store(vm, 0, l428, 0u32, l426)?;
                                ops::i64_store(vm, 0, l428, 8u32, l427)?;
                                l429 = l428;
                                l430 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l431 = s_i32_1;
                                ops::i32_store(vm, 0, l431, 0u32, ops::i32_add(l431, 16i32))?;
                                ops::i32_store(vm, 0, l431, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l431, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l431, 12u32, 1i32)?;
                                l432 = l431;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l433 = s_i32_1;
                                ops::i32_store8(vm, 0, l433, 0u32, l430)?;
                                ops::i32_store(vm, 0, l433, 4u32, l432)?;
                                l434 = l433;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                l435 = s_i32_1;
                                ops::i32_store(vm, 0, l435, 0u32, l416)?;
                                ops::i32_store8(vm, 0, l435, 4u32, l417)?;
                                ops::i32_store(vm, 0, l435, 8u32, l418)?;
                                ops::i32_store(vm, 0, l435, 12u32, l419)?;
                                ops::i64_store(vm, 0, l435, 16u32, l420)?;
                                ops::i64_store(vm, 0, l435, 24u32, l421)?;
                                ops::i32_store(vm, 0, l435, 32u32, l425)?;
                                ops::i32_store(vm, 0, l435, 36u32, l429)?;
                                ops::i32_store(vm, 0, l435, 40u32, l434)?;
                                l436 = l435;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l437 = s_i32_1;
                                ops::i32_store(vm, 0, l437, 0u32, ops::i32_add(l437, 16i32))?;
                                ops::i32_store(vm, 0, l437, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l437, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l437, 12u32, 1i32)?;
                                l438 = l437;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l439 = s_i32_1;
                                ops::i32_store(vm, 0, l439, 0u32, ops::i32_add(l439, 16i32))?;
                                ops::i32_store(vm, 0, l439, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l439, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l439, 12u32, 1i32)?;
                                l440 = l439;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l441 = s_i32_1;
                                ops::i32_store(vm, 0, l441, 0u32, ops::i32_add(l441, 16i32))?;
                                ops::i32_store(vm, 0, l441, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l441, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l441, 12u32, 1i32)?;
                                l442 = l441;
                                l443 = 0i32;
                                l444 = 0i64;
                                l445 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l446 = s_i32_1;
                                ops::i64_store(vm, 0, l446, 0u32, l444)?;
                                ops::i64_store(vm, 0, l446, 8u32, l445)?;
                                l447 = l446;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l448 = s_i32_1;
                                ops::i32_store8(vm, 0, l448, 0u32, l443)?;
                                ops::i32_store(vm, 0, l448, 4u32, l447)?;
                                l449 = l448;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l450 = s_i32_1;
                                ops::i32_store(vm, 0, l450, 0u32, ops::i32_add(l450, 16i32))?;
                                ops::i32_store(vm, 0, l450, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l450, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l450, 12u32, 1i32)?;
                                l451 = l450;
                                l452 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l453 = s_i32_1;
                                ops::i32_store(vm, 0, l453, 0u32, ops::i32_add(l453, 16i32))?;
                                ops::i32_store(vm, 0, l453, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l453, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l453, 12u32, 1i32)?;
                                l454 = l453;
                                l455 = 0i64;
                                l456 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l457 = s_i32_1;
                                ops::i64_store(vm, 0, l457, 0u32, l455)?;
                                ops::i64_store(vm, 0, l457, 8u32, l456)?;
                                l458 = l457;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l459 = s_i32_1;
                                ops::i32_store(vm, 0, l459, 0u32, l452)?;
                                ops::i32_store(vm, 0, l459, 4u32, l454)?;
                                ops::i32_store(vm, 0, l459, 8u32, l458)?;
                                l460 = l459;
                                l461 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l462 = s_i32_1;
                                ops::i32_store(vm, 0, l462, 0u32, ops::i32_add(l462, 16i32))?;
                                ops::i32_store(vm, 0, l462, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l462, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l462, 12u32, 1i32)?;
                                l463 = l462;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l464 = s_i32_1;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l464, 0u32, ops::i32_add(l464, 16i32))?;
                                ops::i32_store(vm, 0, l464, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l464, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l464, 12u32, 1i32)?;
                                l465 = l464;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l466 = s_i32_1;
                                ops::i32_store(vm, 0, l466, 0u32, ops::i32_add(l466, 16i32))?;
                                ops::i32_store(vm, 0, l466, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l466, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l466, 12u32, 1i32)?;
                                l467 = l466;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l468 = s_i32_1;
                                ops::i32_store(vm, 0, l468, 0u32, ops::i32_add(l468, 16i32))?;
                                ops::i32_store(vm, 0, l468, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l468, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l468, 12u32, 1i32)?;
                                l469 = l468;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l470 = s_i32_1;
                                ops::i32_store(vm, 0, l470, 0u32, ops::i32_add(l470, 16i32))?;
                                ops::i32_store(vm, 0, l470, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l470, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l470, 12u32, 1i32)?;
                                l471 = l470;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l472 = s_i32_1;
                                ops::i32_store(vm, 0, l472, 0u32, ops::i32_add(l472, 16i32))?;
                                ops::i32_store(vm, 0, l472, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l472, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l472, 12u32, 1i32)?;
                                l473 = l472;
                                l474 = 0i64;
                                l475 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l476 = s_i32_1;
                                ops::i64_store(vm, 0, l476, 0u32, l474)?;
                                ops::i64_store(vm, 0, l476, 8u32, l475)?;
                                l477 = l476;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 64i32, host)?;
                                l478 = s_i32_1;
                                ops::i32_store8(vm, 0, l478, 0u32, l414)?;
                                ops::i32_store8(vm, 0, l478, 1u32, l415)?;
                                ops::i32_store(vm, 0, l478, 4u32, l436)?;
                                ops::i32_store(vm, 0, l478, 8u32, l438)?;
                                ops::i32_store(vm, 0, l478, 12u32, l440)?;
                                ops::i32_store(vm, 0, l478, 16u32, l442)?;
                                ops::i32_store(vm, 0, l478, 20u32, l449)?;
                                ops::i32_store(vm, 0, l478, 24u32, l451)?;
                                ops::i32_store(vm, 0, l478, 28u32, l460)?;
                                ops::i32_store(vm, 0, l478, 32u32, l461)?;
                                ops::i32_store(vm, 0, l478, 36u32, l463)?;
                                ops::i32_store(vm, 0, l478, 40u32, l465)?;
                                ops::i32_store(vm, 0, l478, 44u32, l467)?;
                                ops::i32_store(vm, 0, l478, 48u32, l469)?;
                                ops::i32_store(vm, 0, l478, 52u32, l471)?;
                                ops::i32_store(vm, 0, l478, 56u32, l473)?;
                                ops::i32_store(vm, 0, l478, 60u32, l477)?;
                                l479 = l478;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l480 = s_i32_1;
                                ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
                                ops::i32_store(vm, 0, l480, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l480, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
                                l481 = l480;
                                l482 = 0i64;
                                l483 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l484 = s_i32_1;
                                ops::i64_store(vm, 0, l484, 0u32, l482)?;
                                ops::i64_store(vm, 0, l484, 8u32, l483)?;
                                l485 = l484;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                l486 = s_i32_1;
                                ops::i32_store8(vm, 0, l486, 0u32, l360)?;
                                ops::i32_store8(vm, 0, l486, 1u32, l361)?;
                                ops::i32_store(vm, 0, l486, 4u32, l368)?;
                                ops::i32_store(vm, 0, l486, 8u32, l411)?;
                                ops::i32_store(vm, 0, l486, 12u32, l413)?;
                                ops::i32_store(vm, 0, l486, 16u32, l479)?;
                                ops::i32_store(vm, 0, l486, 20u32, l481)?;
                                ops::i32_store(vm, 0, l486, 24u32, l485)?;
                                l487 = l486;
                                l488 = 0i32;
                                l489 = 0i32;
                                l490 = 0i32;
                                l491 = 0i64;
                                l492 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l493 = s_i32_1;
                                ops::i64_store(vm, 0, l493, 0u32, l491)?;
                                ops::i64_store(vm, 0, l493, 8u32, l492)?;
                                l494 = l493;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l495 = s_i32_1;
                                ops::i32_store8(vm, 0, l495, 0u32, l490)?;
                                ops::i32_store(vm, 0, l495, 4u32, l494)?;
                                l496 = l495;
                                vm.deduct_1(host)?;
                                l497 = 0i32;
                                l498 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l499 = s_i32_1;
                                ops::i32_store(vm, 0, l499, 0u32, ops::i32_add(l499, 16i32))?;
                                ops::i32_store(vm, 0, l499, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l499, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l499, 12u32, 1i32)?;
                                l500 = l499;
                                l501 = 0i64;
                                l502 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l503 = s_i32_1;
                                ops::i64_store(vm, 0, l503, 0u32, l501)?;
                                ops::i64_store(vm, 0, l503, 8u32, l502)?;
                                l504 = l503;
                                l505 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l506 = s_i32_1;
                                ops::i32_store(vm, 0, l506, 0u32, ops::i32_add(l506, 16i32))?;
                                ops::i32_store(vm, 0, l506, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l506, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l506, 12u32, 1i32)?;
                                l507 = l506;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l508 = s_i32_1;
                                ops::i32_store8(vm, 0, l508, 0u32, l505)?;
                                ops::i32_store(vm, 0, l508, 4u32, l507)?;
                                l509 = l508;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l510 = s_i32_1;
                                ops::i32_store(vm, 0, l510, 0u32, ops::i32_add(l510, 16i32))?;
                                ops::i32_store(vm, 0, l510, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l510, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l510, 12u32, 1i32)?;
                                l511 = l510;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l512 = s_i32_1;
                                ops::i32_store(vm, 0, l512, 0u32, l509)?;
                                ops::i32_store(vm, 0, l512, 4u32, l511)?;
                                l513 = l512;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l514 = s_i32_1;
                                ops::i32_store(vm, 0, l514, 0u32, l498)?;
                                ops::i32_store(vm, 0, l514, 4u32, l500)?;
                                ops::i32_store(vm, 0, l514, 8u32, l504)?;
                                ops::i32_store(vm, 0, l514, 12u32, l513)?;
                                l515 = l514;
                                l516 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l517 = s_i32_1;
                                ops::i32_store(vm, 0, l517, 0u32, ops::i32_add(l517, 16i32))?;
                                ops::i32_store(vm, 0, l517, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l517, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l517, 12u32, 1i32)?;
                                l518 = l517;
                                l519 = 0i64;
                                l520 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l521 = s_i32_1;
                                ops::i64_store(vm, 0, l521, 0u32, l519)?;
                                ops::i64_store(vm, 0, l521, 8u32, l520)?;
                                l522 = l521;
                                l523 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l524 = s_i32_1;
                                ops::i32_store(vm, 0, l524, 0u32, ops::i32_add(l524, 16i32))?;
                                ops::i32_store(vm, 0, l524, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l524, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l524, 12u32, 1i32)?;
                                l525 = l524;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l526 = s_i32_1;
                                ops::i32_store8(vm, 0, l526, 0u32, l523)?;
                                ops::i32_store(vm, 0, l526, 4u32, l525)?;
                                l527 = l526;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l528 = s_i32_1;
                                ops::i32_store(vm, 0, l528, 0u32, ops::i32_add(l528, 16i32))?;
                                ops::i32_store(vm, 0, l528, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l528, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l528, 12u32, 1i32)?;
                                l529 = l528;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l530 = s_i32_1;
                                ops::i32_store(vm, 0, l530, 0u32, l527)?;
                                ops::i32_store(vm, 0, l530, 4u32, l529)?;
                                l531 = l530;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l532 = s_i32_1;
                                ops::i32_store(vm, 0, l532, 0u32, l516)?;
                                ops::i32_store(vm, 0, l532, 4u32, l518)?;
                                ops::i32_store(vm, 0, l532, 8u32, l522)?;
                                ops::i32_store(vm, 0, l532, 12u32, l531)?;
                                l533 = l532;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l534 = s_i32_1;
                                ops::i32_store(vm, 0, l534, 0u32, l497)?;
                                ops::i32_store(vm, 0, l534, 4u32, l515)?;
                                ops::i32_store(vm, 0, l534, 8u32, l533)?;
                                l535 = l534;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l536 = s_i32_1;
                                ops::i32_store(vm, 0, l536, 0u32, ops::i32_add(l536, 16i32))?;
                                ops::i32_store(vm, 0, l536, 4u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l536, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l536, 12u32, 1i32)?;
                                l537 = l536;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l538 = s_i32_1;
                                ops::i32_store(vm, 0, l538, 0u32, l535)?;
                                ops::i32_store(vm, 0, l538, 4u32, l537)?;
                                l539 = l538;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l540 = s_i32_1;
                                ops::i32_store(vm, 0, l540, 0u32, ops::i32_add(l540, 16i32))?;
                                ops::i32_store(vm, 0, l540, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l540, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l540, 12u32, 1i32)?;
                                l541 = l540;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l542 = s_i32_1;
                                ops::i32_store(vm, 0, l542, 0u32, ops::i32_add(l542, 16i32))?;
                                ops::i32_store(vm, 0, l542, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l542, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l542, 12u32, 1i32)?;
                                l543 = l542;
                                l544 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l545 = s_i32_1;
                                ops::i32_store(vm, 0, l545, 0u32, ops::i32_add(l545, 16i32))?;
                                ops::i32_store(vm, 0, l545, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l545, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l545, 12u32, 1i32)?;
                                l546 = l545;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l547 = s_i32_1;
                                ops::i32_store(vm, 0, l547, 0u32, ops::i32_add(l547, 16i32))?;
                                ops::i32_store(vm, 0, l547, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l547, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l547, 12u32, 1i32)?;
                                l548 = l547;
                                l549 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l550 = s_i32_1;
                                ops::i32_store(vm, 0, l550, 0u32, ops::i32_add(l550, 16i32))?;
                                ops::i32_store(vm, 0, l550, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l550, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l550, 12u32, 1i32)?;
                                l551 = l550;
                                l552 = 0i64;
                                l553 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l554 = s_i32_1;
                                ops::i64_store(vm, 0, l554, 0u32, l552)?;
                                ops::i64_store(vm, 0, l554, 8u32, l553)?;
                                l555 = l554;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
                                l556 = s_i32_1;
                                ops::i32_store8(vm, 0, l556, 0u32, l488)?;
                                ops::i32_store8(vm, 0, l556, 1u32, l489)?;
                                ops::i32_store(vm, 0, l556, 4u32, l496)?;
                                ops::i32_store(vm, 0, l556, 8u32, l539)?;
                                ops::i32_store(vm, 0, l556, 12u32, l541)?;
                                ops::i32_store(vm, 0, l556, 16u32, l543)?;
                                ops::i32_store8(vm, 0, l556, 20u32, l544)?;
                                ops::i32_store(vm, 0, l556, 24u32, l546)?;
                                ops::i32_store(vm, 0, l556, 28u32, l548)?;
                                ops::i32_store8(vm, 0, l556, 32u32, l549)?;
                                ops::i32_store(vm, 0, l556, 36u32, l551)?;
                                ops::i32_store(vm, 0, l556, 40u32, l555)?;
                                l557 = l556;
                                l558 = l336;
                                l559 = 0i32;
                                l560 = 0i32;
                                l561 = 0i32;
                                l562 = 0i32;
                                l563 = 0i64;
                                l564 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l565 = s_i32_1;
                                ops::i64_store(vm, 0, l565, 0u32, l563)?;
                                ops::i64_store(vm, 0, l565, 8u32, l564)?;
                                l566 = l565;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l567 = s_i32_1;
                                ops::i32_store8(vm, 0, l567, 0u32, l562)?;
                                ops::i32_store(vm, 0, l567, 4u32, l566)?;
                                l568 = l567;
                                l569 = 0i32;
                                l570 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l571 = s_i32_1;
                                ops::i32_store(vm, 0, l571, 0u32, ops::i32_add(l571, 16i32))?;
                                ops::i32_store(vm, 0, l571, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l571, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l571, 12u32, 1i32)?;
                                l572 = l571;
                                l573 = 0i64;
                                l574 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l575 = s_i32_1;
                                ops::i64_store(vm, 0, l575, 0u32, l573)?;
                                ops::i64_store(vm, 0, l575, 8u32, l574)?;
                                l576 = l575;
                                l577 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l578 = s_i32_1;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l578, 0u32, ops::i32_add(l578, 16i32))?;
                                ops::i32_store(vm, 0, l578, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l578, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l578, 12u32, 1i32)?;
                                l579 = l578;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l580 = s_i32_1;
                                ops::i32_store8(vm, 0, l580, 0u32, l577)?;
                                ops::i32_store(vm, 0, l580, 4u32, l579)?;
                                l581 = l580;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l582 = s_i32_1;
                                ops::i32_store(vm, 0, l582, 0u32, ops::i32_add(l582, 16i32))?;
                                ops::i32_store(vm, 0, l582, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l582, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l582, 12u32, 1i32)?;
                                l583 = l582;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l584 = s_i32_1;
                                ops::i32_store(vm, 0, l584, 0u32, l581)?;
                                ops::i32_store(vm, 0, l584, 4u32, l583)?;
                                l585 = l584;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l586 = s_i32_1;
                                ops::i32_store(vm, 0, l586, 0u32, l570)?;
                                ops::i32_store(vm, 0, l586, 4u32, l572)?;
                                ops::i32_store(vm, 0, l586, 8u32, l576)?;
                                ops::i32_store(vm, 0, l586, 12u32, l585)?;
                                l587 = l586;
                                l588 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l589 = s_i32_1;
                                ops::i32_store(vm, 0, l589, 0u32, ops::i32_add(l589, 16i32))?;
                                ops::i32_store(vm, 0, l589, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l589, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l589, 12u32, 1i32)?;
                                l590 = l589;
                                l591 = 0i64;
                                l592 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l593 = s_i32_1;
                                ops::i64_store(vm, 0, l593, 0u32, l591)?;
                                ops::i64_store(vm, 0, l593, 8u32, l592)?;
                                l594 = l593;
                                l595 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l596 = s_i32_1;
                                ops::i32_store(vm, 0, l596, 0u32, ops::i32_add(l596, 16i32))?;
                                ops::i32_store(vm, 0, l596, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l596, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l596, 12u32, 1i32)?;
                                l597 = l596;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l598 = s_i32_1;
                                ops::i32_store8(vm, 0, l598, 0u32, l595)?;
                                ops::i32_store(vm, 0, l598, 4u32, l597)?;
                                l599 = l598;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l600 = s_i32_1;
                                ops::i32_store(vm, 0, l600, 0u32, ops::i32_add(l600, 16i32))?;
                                ops::i32_store(vm, 0, l600, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l600, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l600, 12u32, 1i32)?;
                                l601 = l600;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l602 = s_i32_1;
                                ops::i32_store(vm, 0, l602, 0u32, l599)?;
                                ops::i32_store(vm, 0, l602, 4u32, l601)?;
                                l603 = l602;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l604 = s_i32_1;
                                ops::i32_store(vm, 0, l604, 0u32, l588)?;
                                ops::i32_store(vm, 0, l604, 4u32, l590)?;
                                ops::i32_store(vm, 0, l604, 8u32, l594)?;
                                ops::i32_store(vm, 0, l604, 12u32, l603)?;
                                l605 = l604;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l606 = s_i32_1;
                                ops::i32_store(vm, 0, l606, 0u32, l569)?;
                                ops::i32_store(vm, 0, l606, 4u32, l587)?;
                                ops::i32_store(vm, 0, l606, 8u32, l605)?;
                                l607 = l606;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l608 = s_i32_1;
                                ops::i32_store(vm, 0, l608, 0u32, ops::i32_add(l608, 16i32))?;
                                ops::i32_store(vm, 0, l608, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l608, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l608, 12u32, 1i32)?;
                                l609 = l608;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l610 = s_i32_1;
                                ops::i32_store(vm, 0, l610, 0u32, l607)?;
                                ops::i32_store(vm, 0, l610, 4u32, l609)?;
                                l611 = l610;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l612 = s_i32_1;
                                ops::i32_store(vm, 0, l612, 0u32, ops::i32_add(l612, 16i32))?;
                                ops::i32_store(vm, 0, l612, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l612, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l612, 12u32, 1i32)?;
                                l613 = l612;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l614 = s_i32_1;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l614, 0u32, ops::i32_add(l614, 16i32))?;
                                ops::i32_store(vm, 0, l614, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l614, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l614, 12u32, 1i32)?;
                                l615 = l614;
                                l616 = 0i64;
                                l617 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l618 = s_i32_1;
                                ops::i64_store(vm, 0, l618, 0u32, l616)?;
                                ops::i64_store(vm, 0, l618, 8u32, l617)?;
                                l619 = l618;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l620 = s_i32_1;
                                ops::i32_store8(vm, 0, l620, 0u32, l559)?;
                                ops::i32_store8(vm, 0, l620, 1u32, l560)?;
                                ops::i32_store8(vm, 0, l620, 2u32, l561)?;
                                ops::i32_store(vm, 0, l620, 4u32, l568)?;
                                ops::i32_store(vm, 0, l620, 8u32, l611)?;
                                ops::i32_store(vm, 0, l620, 12u32, l613)?;
                                ops::i32_store(vm, 0, l620, 16u32, l615)?;
                                ops::i32_store(vm, 0, l620, 20u32, l619)?;
                                l621 = l620;
                                l622 = 0i32;
                                l623 = 0i32;
                                l624 = 0i32;
                                l625 = 0i64;
                                l626 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l627 = s_i32_1;
                                ops::i64_store(vm, 0, l627, 0u32, l625)?;
                                ops::i64_store(vm, 0, l627, 8u32, l626)?;
                                l628 = l627;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l629 = s_i32_1;
                                ops::i32_store8(vm, 0, l629, 0u32, l624)?;
                                ops::i32_store(vm, 0, l629, 4u32, l628)?;
                                l630 = l629;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l631 = s_i32_1;
                                ops::i32_store(vm, 0, l631, 0u32, ops::i32_add(l631, 16i32))?;
                                ops::i32_store(vm, 0, l631, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l631, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l631, 12u32, 1i32)?;
                                l632 = l631;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l633 = s_i32_1;
                                ops::i32_store(vm, 0, l633, 0u32, ops::i32_add(l633, 16i32))?;
                                ops::i32_store(vm, 0, l633, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l633, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l633, 12u32, 1i32)?;
                                l634 = l633;
                                l635 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l636 = s_i32_1;
                                ops::i32_store(vm, 0, l636, 0u32, ops::i32_add(l636, 16i32))?;
                                ops::i32_store(vm, 0, l636, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l636, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l636, 12u32, 1i32)?;
                                l637 = l636;
                                l638 = 0i64;
                                l639 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l640 = s_i32_1;
                                ops::i64_store(vm, 0, l640, 0u32, l638)?;
                                ops::i64_store(vm, 0, l640, 8u32, l639)?;
                                l641 = l640;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                l642 = s_i32_1;
                                ops::i32_store8(vm, 0, l642, 0u32, l622)?;
                                ops::i32_store8(vm, 0, l642, 1u32, l623)?;
                                ops::i32_store(vm, 0, l642, 4u32, l630)?;
                                ops::i32_store(vm, 0, l642, 8u32, l632)?;
                                ops::i32_store(vm, 0, l642, 12u32, l634)?;
                                ops::i32_store8(vm, 0, l642, 16u32, l635)?;
                                ops::i32_store(vm, 0, l642, 20u32, l637)?;
                                ops::i32_store(vm, 0, l642, 24u32, l641)?;
                                l643 = l642;
                                l644 = 0i32;
                                l645 = 0i32;
                                l646 = 0i32;
                                l647 = 0i64;
                                l648 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l649 = s_i32_1;
                                ops::i64_store(vm, 0, l649, 0u32, l647)?;
                                ops::i64_store(vm, 0, l649, 8u32, l648)?;
                                l650 = l649;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l651 = s_i32_1;
                                ops::i32_store8(vm, 0, l651, 0u32, l646)?;
                                ops::i32_store(vm, 0, l651, 4u32, l650)?;
                                l652 = l651;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l653 = s_i32_1;
                                ops::i32_store(vm, 0, l653, 0u32, ops::i32_add(l653, 16i32))?;
                                ops::i32_store(vm, 0, l653, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l653, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l653, 12u32, 1i32)?;
                                l654 = l653;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l655 = s_i32_1;
                                ops::i32_store(vm, 0, l655, 0u32, ops::i32_add(l655, 16i32))?;
                                ops::i32_store(vm, 0, l655, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l655, 8u32, 0i32)?;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l655, 12u32, 1i32)?;
                                l656 = l655;
                                l657 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l658 = s_i32_1;
                                ops::i32_store(vm, 0, l658, 0u32, ops::i32_add(l658, 16i32))?;
                                ops::i32_store(vm, 0, l658, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l658, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l658, 12u32, 1i32)?;
                                l659 = l658;
                                l660 = 0i64;
                                l661 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l662 = s_i32_1;
                                ops::i64_store(vm, 0, l662, 0u32, l660)?;
                                ops::i64_store(vm, 0, l662, 8u32, l661)?;
                                l663 = l662;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                l664 = s_i32_1;
                                ops::i32_store8(vm, 0, l664, 0u32, l644)?;
                                ops::i32_store8(vm, 0, l664, 1u32, l645)?;
                                ops::i32_store(vm, 0, l664, 4u32, l652)?;
                                ops::i32_store(vm, 0, l664, 8u32, l654)?;
                                ops::i32_store(vm, 0, l664, 12u32, l656)?;
                                ops::i32_store8(vm, 0, l664, 16u32, l657)?;
                                ops::i32_store(vm, 0, l664, 20u32, l659)?;
                                ops::i32_store(vm, 0, l664, 24u32, l663)?;
                                l665 = l664;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                l666 = s_i32_1;
                                ops::i32_store(vm, 0, l666, 0u32, l337)?;
                                ops::i32_store(vm, 0, l666, 4u32, l359)?;
                                ops::i32_store(vm, 0, l666, 8u32, l487)?;
                                ops::i32_store(vm, 0, l666, 12u32, l557)?;
                                ops::i32_store(vm, 0, l666, 16u32, l558)?;
                                ops::i32_store(vm, 0, l666, 20u32, l621)?;
                                ops::i32_store(vm, 0, l666, 24u32, l643)?;
                                ops::i32_store(vm, 0, l666, 28u32, l665)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l286, l666, host)?;
                            }
                            l335 = ops::i32_add(l335, 1i32);
                            continue 'blk_29;
                            break 'blk_29;
                        }
                    }
                    l287 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 13usize, l0, l51, l2, l105, host)?;
                    l667 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l667, 0u32)?;
                    'blk_31: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l668 = 0i32;
                            l669 = 0i32;
                            l670 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l671 = s_i32_0;
                            ops::i32_store(vm, 0, l671, 0u32, ops::i32_add(l671, 16i32))?;
                            ops::i32_store(vm, 0, l671, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l671, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l671, 12u32, 1i32)?;
                            l672 = l671;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l673 = s_i32_0;
                            ops::i32_store8(vm, 0, l673, 0u32, l670)?;
                            ops::i32_store(vm, 0, l673, 4u32, l672)?;
                            l674 = l673;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l675 = s_i32_0;
                            ops::i32_store(vm, 0, l675, 0u32, ops::i32_add(l675, 16i32))?;
                            ops::i32_store(vm, 0, l675, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l675, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l675, 12u32, 1i32)?;
                            l676 = l675;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l677 = s_i32_0;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l677, 0u32, ops::i32_add(l677, 16i32))?;
                            ops::i32_store(vm, 0, l677, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l677, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l677, 12u32, 1i32)?;
                            l678 = l677;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l679 = s_i32_0;
                            ops::i32_store(vm, 0, l679, 0u32, ops::i32_add(l679, 16i32))?;
                            ops::i32_store(vm, 0, l679, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l679, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l679, 12u32, 1i32)?;
                            l680 = l679;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l681 = s_i32_0;
                            ops::i32_store8(vm, 0, l681, 0u32, l669)?;
                            ops::i32_store(vm, 0, l681, 4u32, l674)?;
                            ops::i32_store(vm, 0, l681, 8u32, l676)?;
                            ops::i32_store(vm, 0, l681, 12u32, l678)?;
                            ops::i32_store(vm, 0, l681, 16u32, l680)?;
                            l682 = l681;
                            l683 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l684 = s_i32_0;
                            ops::i32_store(vm, 0, l684, 0u32, l682)?;
                            ops::i64_store(vm, 0, l684, 8u32, l683)?;
                            l685 = l684;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l667, 8u32)?;
                            l686 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l687 = s_i32_0;
                            ops::i32_store8(vm, 0, l687, 0u32, l668)?;
                            ops::i32_store(vm, 0, l687, 4u32, l685)?;
                            ops::i32_store8(vm, 0, l687, 8u32, l686)?;
                            l688 = l687;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l688);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l667, 4u32)?;
                    l689 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l690 = s_i32_0;
                    ops::i32_store(vm, 0, l690, 0u32, ops::i32_add(l690, 16i32))?;
                    ops::i32_store(vm, 0, l690, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l690, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l690, 12u32, 1i32)?;
                    l105 = l690;
                    s_i32_0 = ops::i32_load(vm, 0, l689, 0u32)?;
                    l691 = s_i32_0;
                    'blk_32: {
                        if ops::i32_eqz(l5) != 0 {
                            l692 = l691;
                            s_i32_0 = ops::i32_load(vm, 0, l692, 0u32)?;
                            'blk_33: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l692, 12u32)?;
                                    l693 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l693, 20u32)?;
                                    'blk_34: {
                                        if s_i32_0 != 0 {
                                            l694 = 0i32;
                                            l695 = 0i32;
                                            l696 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l697 = s_i32_0;
                                            ops::i32_store(vm, 0, l697, 0u32, ops::i32_add(l697, 16i32))?;
                                            ops::i32_store(vm, 0, l697, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l697, 8u32, 0i32)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l697, 12u32, 1i32)?;
                                            l698 = l697;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l699 = s_i32_0;
                                            ops::i32_store8(vm, 0, l699, 0u32, l696)?;
                                            ops::i32_store(vm, 0, l699, 4u32, l698)?;
                                            l700 = l699;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l701 = s_i32_0;
                                            ops::i32_store(vm, 0, l701, 0u32, ops::i32_add(l701, 16i32))?;
                                            ops::i32_store(vm, 0, l701, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l701, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l701, 12u32, 1i32)?;
                                            l702 = l701;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l703 = s_i32_0;
                                            ops::i32_store(vm, 0, l703, 0u32, ops::i32_add(l703, 16i32))?;
                                            ops::i32_store(vm, 0, l703, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l703, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l703, 12u32, 1i32)?;
                                            l704 = l703;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l705 = s_i32_0;
                                            ops::i32_store(vm, 0, l705, 0u32, ops::i32_add(l705, 16i32))?;
                                            ops::i32_store(vm, 0, l705, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l705, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l705, 12u32, 1i32)?;
                                            l706 = l705;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                            l707 = s_i32_0;
                                            ops::i32_store8(vm, 0, l707, 0u32, l695)?;
                                            ops::i32_store(vm, 0, l707, 4u32, l700)?;
                                            ops::i32_store(vm, 0, l707, 8u32, l702)?;
                                            ops::i32_store(vm, 0, l707, 12u32, l704)?;
                                            ops::i32_store(vm, 0, l707, 16u32, l706)?;
                                            l708 = l707;
                                            l709 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l710 = s_i32_0;
                                            ops::i32_store(vm, 0, l710, 0u32, l708)?;
                                            ops::i64_store(vm, 0, l710, 8u32, l709)?;
                                            l711 = l710;
                                            l712 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l713 = s_i32_0;
                                            ops::i32_store8(vm, 0, l713, 0u32, l694)?;
                                            ops::i32_store(vm, 0, l713, 4u32, l711)?;
                                            ops::i32_store8(vm, 0, l713, 8u32, l712)?;
                                            l714 = l713;
                                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                                            return Ok(l714);
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l286, l691, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l689, 8u32)?;
                    l51 = s_i64_0;
                }
            }
            continue 'blk_23;
            break 'blk_23;
        }
    }
    'blk_35: {
        if ops::i32_eqz(l287) != 0 {
            l715 = 0i32;
            l716 = 0i32;
            l717 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l718 = s_i32_0;
            ops::i32_store(vm, 0, l718, 0u32, ops::i32_add(l718, 16i32))?;
            ops::i32_store(vm, 0, l718, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l718, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l718, 12u32, 1i32)?;
            l719 = l718;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l720 = s_i32_0;
            ops::i32_store8(vm, 0, l720, 0u32, l717)?;
            ops::i32_store(vm, 0, l720, 4u32, l719)?;
            l721 = l720;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l722 = s_i32_0;
            ops::i32_store(vm, 0, l722, 0u32, ops::i32_add(l722, 16i32))?;
            ops::i32_store(vm, 0, l722, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l722, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l722, 12u32, 1i32)?;
            l723 = l722;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l724 = s_i32_0;
            ops::i32_store(vm, 0, l724, 0u32, ops::i32_add(l724, 16i32))?;
            ops::i32_store(vm, 0, l724, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l724, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l724, 12u32, 1i32)?;
            l725 = l724;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l726 = s_i32_0;
            ops::i32_store(vm, 0, l726, 0u32, ops::i32_add(l726, 16i32))?;
            ops::i32_store(vm, 0, l726, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l726, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l726, 12u32, 1i32)?;
            l727 = l726;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l728 = s_i32_0;
            ops::i32_store8(vm, 0, l728, 0u32, l716)?;
            ops::i32_store(vm, 0, l728, 4u32, l721)?;
            ops::i32_store(vm, 0, l728, 8u32, l723)?;
            ops::i32_store(vm, 0, l728, 12u32, l725)?;
            ops::i32_store(vm, 0, l728, 16u32, l727)?;
            l729 = l728;
            l730 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l731 = s_i32_0;
            ops::i32_store(vm, 0, l731, 0u32, l729)?;
            ops::i64_store(vm, 0, l731, 8u32, l730)?;
            l732 = l731;
            l733 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l734 = s_i32_0;
            ops::i32_store8(vm, 0, l734, 0u32, l715)?;
            ops::i32_store(vm, 0, l734, 4u32, l732)?;
            ops::i32_store8(vm, 0, l734, 8u32, l733)?;
            l735 = l734;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l735);
        } else {
        }
    }
    l736 = 1i32;
    l737 = l5;
    l738 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l104, host)?;
    l739 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
    l740 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l286, host)?;
    l741 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l742 = s_i32_0;
    ops::i32_store8(vm, 0, l742, 0u32, l737)?;
    ops::i32_store(vm, 0, l742, 4u32, l738)?;
    ops::i32_store(vm, 0, l742, 8u32, l739)?;
    ops::i32_store(vm, 0, l742, 12u32, l740)?;
    ops::i32_store(vm, 0, l742, 16u32, l741)?;
    l743 = l742;
    l744 = l51;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l745 = s_i32_0;
    ops::i32_store(vm, 0, l745, 0u32, l743)?;
    ops::i64_store(vm, 0, l745, 8u32, l744)?;
    l746 = l745;
    l747 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l748 = s_i32_0;
    ops::i32_store8(vm, 0, l748, 0u32, l736)?;
    ops::i32_store(vm, 0, l748, 4u32, l746)?;
    ops::i32_store8(vm, 0, l748, 8u32, l747)?;
    l749 = l748;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l749);
    }

    #[inline(never)]
    pub fn f_7bf5f9a150b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, 1i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l4)?;
            ops::i32_store(vm, 0, l16, 4u32, l9)?;
            ops::i32_store(vm, 0, l16, 8u32, l11)?;
            ops::i32_store(vm, 0, l16, 12u32, l13)?;
            ops::i32_store(vm, 0, l16, 16u32, l15)?;
            l17 = l16;
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l3)?;
            ops::i32_store(vm, 0, l19, 4u32, l17)?;
            ops::i32_store8(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l21 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l21, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, 1i64, host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l23 = 0i32;
            l24 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l36 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l36, 0u32, l24)?;
            ops::i32_store(vm, 0, l36, 4u32, l29)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store(vm, 0, l36, 12u32, l33)?;
            ops::i32_store(vm, 0, l36, 16u32, l35)?;
            l37 = l36;
            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 8u32)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l23)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l40);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l41 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l41, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, 1i64, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l43 = 0i32;
            l44 = 0i32;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l45)?;
            ops::i32_store(vm, 0, l48, 4u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l56 = s_i32_0;
            ops::i32_store8(vm, 0, l56, 0u32, l44)?;
            ops::i32_store(vm, 0, l56, 4u32, l49)?;
            ops::i32_store(vm, 0, l56, 8u32, l51)?;
            ops::i32_store(vm, 0, l56, 12u32, l53)?;
            ops::i32_store(vm, 0, l56, 16u32, l55)?;
            l57 = l56;
            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 8u32)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l43)?;
            ops::i32_store(vm, 0, l59, 4u32, l57)?;
            ops::i32_store8(vm, 0, l59, 8u32, l58)?;
            l60 = l59;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l60);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l61 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l62 = 0i32;
            l63 = 0i32;
            l64 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l65 = s_i32_0;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            l66 = l65;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l67 = s_i32_0;
            ops::i32_store8(vm, 0, l67, 0u32, l64)?;
            ops::i32_store(vm, 0, l67, 4u32, l66)?;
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
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l73 = s_i32_0;
            ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
            ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
            l74 = l73;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l75 = s_i32_0;
            ops::i32_store8(vm, 0, l75, 0u32, l63)?;
            ops::i32_store(vm, 0, l75, 4u32, l68)?;
            ops::i32_store(vm, 0, l75, 8u32, l70)?;
            ops::i32_store(vm, 0, l75, 12u32, l72)?;
            ops::i32_store(vm, 0, l75, 16u32, l74)?;
            l76 = l75;
            l77 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l78 = s_i32_0;
            ops::i32_store8(vm, 0, l78, 0u32, l62)?;
            ops::i32_store(vm, 0, l78, 4u32, l76)?;
            ops::i32_store8(vm, 0, l78, 8u32, l77)?;
            l79 = l78;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l79);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l80 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l81 = 1i32;
            l82 = l80;
            l83 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l84 = s_i32_0;
            ops::i32_store8(vm, 0, l84, 0u32, l81)?;
            ops::i32_store(vm, 0, l84, 4u32, l82)?;
            ops::i32_store8(vm, 0, l84, 8u32, l83)?;
            s_i32_0 = l84;
        } else {
            l85 = 1i32;
            l86 = l80;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l80, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
            l87 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l88 = s_i32_0;
            vm.memory_copy(0, 0, l88, l86, 20i32, host)?;
            ops::i32_store(vm, 0, l88, 12u32, l87)?;
            l89 = l88;
            l90 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l91 = s_i32_0;
            ops::i32_store8(vm, 0, l91, 0u32, l85)?;
            ops::i32_store(vm, 0, l91, 4u32, l89)?;
            ops::i32_store8(vm, 0, l91, 8u32, l90)?;
            s_i32_0 = l91;
        }
    }
    l92 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_58af11d7e0af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l4, 1i64, host)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l6 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                    l8 = l7;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 8u32)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l6)?;
                    ops::i32_store(vm, 0, l10, 4u32, l8)?;
                    ops::i32_store8(vm, 0, l10, 8u32, l9)?;
                    l11 = l10;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l11);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l4 = s_i64_0;
            'blk_4: {
                if ops::i64_eq(l4, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, l4, 1i64, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                    l16 = l15;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 8u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_6: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = l21;
                } else {
                    l22 = l21;
                    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l21, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l24 = s_i32_0;
                    vm.memory_copy(0, 0, l24, l22, 20i32, host)?;
                    ops::i32_store(vm, 0, l24, 12u32, l23)?;
                    s_i32_0 = l24;
                }
            }
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l25, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
            l4 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
    'blk_7: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            l30 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l27)?;
            ops::i32_store(vm, 0, l31, 4u32, l29)?;
            ops::i32_store8(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    l33 = 1i32;
    l34 = l26;
    l35 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l36 = s_i32_0;
    ops::i32_store8(vm, 0, l36, 0u32, l33)?;
    ops::i32_store(vm, 0, l36, 4u32, l34)?;
    ops::i32_store8(vm, 0, l36, 8u32, l35)?;
    l37 = l36;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_358b5979eb4a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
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
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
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
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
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
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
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
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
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
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i64 = 0i64;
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
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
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
    let mut l292: i64 = 0i64;
    let mut l293: i64 = 0i64;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i64 = 0i64;
    let mut l302: i64 = 0i64;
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
    let mut l314: i64 = 0i64;
    let mut l315: i64 = 0i64;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i64 = 0i64;
    let mut l324: i64 = 0i64;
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
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i32 = 0i32;
    let mut l341: i32 = 0i32;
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
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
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
    let mut l367: i64 = 0i64;
    let mut l368: i64 = 0i64;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i64 = 0i64;
    let mut l377: i64 = 0i64;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i64 = 0i64;
    let mut l387: i64 = 0i64;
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
    let mut l404: i64 = 0i64;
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
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i64 = 0i64;
    let mut l434: i64 = 0i64;
    let mut l435: i64 = 0i64;
    let mut l436: i64 = 0i64;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i64 = 0i64;
    let mut l440: i64 = 0i64;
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
    let mut l456: i32 = 0i32;
    let mut l457: i64 = 0i64;
    let mut l458: i64 = 0i64;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i64 = 0i64;
    let mut l469: i64 = 0i64;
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
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i64 = 0i64;
    let mut l488: i64 = 0i64;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i64 = 0i64;
    let mut l496: i64 = 0i64;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i64 = 0i64;
    let mut l505: i64 = 0i64;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i64 = 0i64;
    let mut l515: i64 = 0i64;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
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
    let mut l532: i64 = 0i64;
    let mut l533: i64 = 0i64;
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
    let mut l565: i64 = 0i64;
    let mut l566: i64 = 0i64;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i64 = 0i64;
    let mut l575: i64 = 0i64;
    let mut l576: i32 = 0i32;
    let mut l577: i32 = 0i32;
    let mut l578: i32 = 0i32;
    let mut l579: i32 = 0i32;
    let mut l580: i32 = 0i32;
    let mut l581: i32 = 0i32;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i64 = 0i64;
    let mut l585: i64 = 0i64;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i32 = 0i32;
    let mut l594: i64 = 0i64;
    let mut l595: i64 = 0i64;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut l605: i32 = 0i32;
    let mut l606: i32 = 0i32;
    let mut l607: i32 = 0i32;
    let mut l608: i32 = 0i32;
    let mut l609: i32 = 0i32;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i64 = 0i64;
    let mut l613: i64 = 0i64;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i32 = 0i32;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i32 = 0i32;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i32 = 0i32;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i32 = 0i32;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i32 = 0i32;
    let mut l629: i32 = 0i32;
    let mut l630: i32 = 0i32;
    let mut l631: i32 = 0i32;
    let mut l632: i32 = 0i32;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i32 = 0i32;
    let mut l636: i32 = 0i32;
    let mut l637: i64 = 0i64;
    let mut l638: i64 = 0i64;
    let mut l639: i32 = 0i32;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i32 = 0i32;
    let mut l646: i64 = 0i64;
    let mut l647: i64 = 0i64;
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
    let mut l659: i64 = 0i64;
    let mut l660: i64 = 0i64;
    let mut l661: i32 = 0i32;
    let mut l662: i32 = 0i32;
    let mut l663: i32 = 0i32;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i64 = 0i64;
    let mut l669: i64 = 0i64;
    let mut l670: i32 = 0i32;
    let mut l671: i32 = 0i32;
    let mut l672: i32 = 0i32;
    let mut l673: i32 = 0i32;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i32 = 0i32;
    let mut l681: i64 = 0i64;
    let mut l682: i64 = 0i64;
    let mut l683: i32 = 0i32;
    let mut l684: i32 = 0i32;
    let mut l685: i32 = 0i32;
    let mut l686: i32 = 0i32;
    let mut l687: i32 = 0i32;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i32 = 0i32;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i32 = 0i32;
    let mut l695: i32 = 0i32;
    let mut l696: i32 = 0i32;
    let mut l697: i32 = 0i32;
    let mut l698: i64 = 0i64;
    let mut l699: i64 = 0i64;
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
    let mut l711: i64 = 0i64;
    let mut l712: i64 = 0i64;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i64 = 0i64;
    let mut l721: i64 = 0i64;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i64 = 0i64;
    let mut l731: i64 = 0i64;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i32 = 0i32;
    let mut l735: i32 = 0i32;
    let mut l736: i32 = 0i32;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i32 = 0i32;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i32 = 0i32;
    let mut l745: i32 = 0i32;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i64 = 0i64;
    let mut l749: i64 = 0i64;
    let mut l750: i32 = 0i32;
    let mut l751: i32 = 0i32;
    let mut l752: i32 = 0i32;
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
    let mut l778: i64 = 0i64;
    let mut l779: i64 = 0i64;
    let mut l780: i64 = 0i64;
    let mut l781: i32 = 0i32;
    let mut l782: i32 = 0i32;
    let mut l783: i64 = 0i64;
    let mut l784: i64 = 0i64;
    let mut l785: i32 = 0i32;
    let mut l786: i32 = 0i32;
    let mut l787: i32 = 0i32;
    let mut l788: i32 = 0i32;
    let mut l789: i32 = 0i32;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i32 = 0i32;
    let mut l793: i32 = 0i32;
    let mut l794: i32 = 0i32;
    let mut l795: i32 = 0i32;
    let mut l796: i32 = 0i32;
    let mut l797: i32 = 0i32;
    let mut l798: i32 = 0i32;
    let mut l799: i32 = 0i32;
    let mut l800: i32 = 0i32;
    let mut l801: i64 = 0i64;
    let mut l802: i64 = 0i64;
    let mut l803: i32 = 0i32;
    let mut l804: i32 = 0i32;
    let mut l805: i32 = 0i32;
    let mut l806: i32 = 0i32;
    let mut l807: i32 = 0i32;
    let mut l808: i32 = 0i32;
    let mut l809: i32 = 0i32;
    let mut l810: i32 = 0i32;
    let mut l811: i32 = 0i32;
    let mut l812: i64 = 0i64;
    let mut l813: i64 = 0i64;
    let mut l814: i32 = 0i32;
    let mut l815: i32 = 0i32;
    let mut l816: i32 = 0i32;
    let mut l817: i32 = 0i32;
    let mut l818: i32 = 0i32;
    let mut l819: i32 = 0i32;
    let mut l820: i32 = 0i32;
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
    let mut l831: i64 = 0i64;
    let mut l832: i64 = 0i64;
    let mut l833: i32 = 0i32;
    let mut l834: i32 = 0i32;
    let mut l835: i32 = 0i32;
    let mut l836: i32 = 0i32;
    let mut l837: i32 = 0i32;
    let mut l838: i32 = 0i32;
    let mut l839: i64 = 0i64;
    let mut l840: i64 = 0i64;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i32 = 0i32;
    let mut l844: i32 = 0i32;
    let mut l845: i32 = 0i32;
    let mut l846: i32 = 0i32;
    let mut l847: i32 = 0i32;
    let mut l848: i64 = 0i64;
    let mut l849: i64 = 0i64;
    let mut l850: i32 = 0i32;
    let mut l851: i32 = 0i32;
    let mut l852: i32 = 0i32;
    let mut l853: i32 = 0i32;
    let mut l854: i32 = 0i32;
    let mut l855: i32 = 0i32;
    let mut l856: i32 = 0i32;
    let mut l857: i32 = 0i32;
    let mut l858: i64 = 0i64;
    let mut l859: i64 = 0i64;
    let mut l860: i32 = 0i32;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i32 = 0i32;
    let mut l864: i32 = 0i32;
    let mut l865: i32 = 0i32;
    let mut l866: i32 = 0i32;
    let mut l867: i32 = 0i32;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i32 = 0i32;
    let mut l874: i32 = 0i32;
    let mut l875: i32 = 0i32;
    let mut l876: i64 = 0i64;
    let mut l877: i64 = 0i64;
    let mut l878: i32 = 0i32;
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
    let mut l889: i32 = 0i32;
    let mut l890: i32 = 0i32;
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
    let mut l909: i64 = 0i64;
    let mut l910: i64 = 0i64;
    let mut l911: i32 = 0i32;
    let mut l912: i32 = 0i32;
    let mut l913: i32 = 0i32;
    let mut l914: i32 = 0i32;
    let mut l915: i32 = 0i32;
    let mut l916: i32 = 0i32;
    let mut l917: i32 = 0i32;
    let mut l918: i64 = 0i64;
    let mut l919: i64 = 0i64;
    let mut l920: i32 = 0i32;
    let mut l921: i32 = 0i32;
    let mut l922: i32 = 0i32;
    let mut l923: i32 = 0i32;
    let mut l924: i32 = 0i32;
    let mut l925: i32 = 0i32;
    let mut l926: i32 = 0i32;
    let mut l927: i32 = 0i32;
    let mut l928: i64 = 0i64;
    let mut l929: i64 = 0i64;
    let mut l930: i32 = 0i32;
    let mut l931: i32 = 0i32;
    let mut l932: i32 = 0i32;
    let mut l933: i32 = 0i32;
    let mut l934: i32 = 0i32;
    let mut l935: i32 = 0i32;
    let mut l936: i32 = 0i32;
    let mut l937: i32 = 0i32;
    let mut l938: i64 = 0i64;
    let mut l939: i64 = 0i64;
    let mut l940: i32 = 0i32;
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
    let mut l956: i64 = 0i64;
    let mut l957: i64 = 0i64;
    let mut l958: i32 = 0i32;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut l961: i32 = 0i32;
    let mut l962: i32 = 0i32;
    let mut l963: i32 = 0i32;
    let mut l964: i32 = 0i32;
    let mut l965: i32 = 0i32;
    let mut l966: i32 = 0i32;
    let mut l967: i32 = 0i32;
    let mut l968: i32 = 0i32;
    let mut l969: i32 = 0i32;
    let mut l970: i32 = 0i32;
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
    let mut l984: i32 = 0i32;
    let mut l985: i32 = 0i32;
    let mut l986: i32 = 0i32;
    let mut l987: i32 = 0i32;
    let mut l988: i32 = 0i32;
    let mut l989: i32 = 0i32;
    let mut l990: i64 = 0i64;
    let mut l991: i64 = 0i64;
    let mut l992: i32 = 0i32;
    let mut l993: i32 = 0i32;
    let mut l994: i32 = 0i32;
    let mut l995: i32 = 0i32;
    let mut l996: i32 = 0i32;
    let mut l997: i32 = 0i32;
    let mut l998: i32 = 0i32;
    let mut l999: i32 = 0i32;
    let mut l1000: i32 = 0i32;
    let mut l1001: i32 = 0i32;
    let mut l1002: i32 = 0i32;
    let mut l1003: i64 = 0i64;
    let mut l1004: i64 = 0i64;
    let mut l1005: i32 = 0i32;
    let mut l1006: i32 = 0i32;
    let mut l1007: i32 = 0i32;
    let mut l1008: i32 = 0i32;
    let mut l1009: i32 = 0i32;
    let mut l1010: i32 = 0i32;
    let mut l1011: i32 = 0i32;
    let mut l1012: i64 = 0i64;
    let mut l1013: i64 = 0i64;
    let mut l1014: i32 = 0i32;
    let mut l1015: i32 = 0i32;
    let mut l1016: i32 = 0i32;
    let mut l1017: i32 = 0i32;
    let mut l1018: i32 = 0i32;
    let mut l1019: i32 = 0i32;
    let mut l1020: i32 = 0i32;
    let mut l1021: i32 = 0i32;
    let mut l1022: i32 = 0i32;
    let mut l1023: i32 = 0i32;
    let mut l1024: i32 = 0i32;
    let mut l1025: i64 = 0i64;
    let mut l1026: i64 = 0i64;
    let mut l1027: i32 = 0i32;
    let mut l1028: i32 = 0i32;
    let mut l1029: i32 = 0i32;
    let mut l1030: i32 = 0i32;
    let mut l1031: i32 = 0i32;
    let mut l1032: i32 = 0i32;
    let mut l1033: i32 = 0i32;
    let mut l1034: i32 = 0i32;
    let mut l1035: i32 = 0i32;
    let mut l1036: i32 = 0i32;
    let mut l1037: i32 = 0i32;
    let mut l1038: i32 = 0i32;
    let mut l1039: i32 = 0i32;
    let mut l1040: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            l6 = 0i32;
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l8)?;
            ops::i32_store(vm, 0, l13, 4u32, l12)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = 0i64;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l6)?;
            ops::i32_store8(vm, 0, l26, 1u32, l7)?;
            ops::i32_store(vm, 0, l26, 4u32, l14)?;
            ops::i32_store(vm, 0, l26, 8u32, l16)?;
            ops::i32_store(vm, 0, l26, 12u32, l18)?;
            ops::i32_store8(vm, 0, l26, 16u32, l19)?;
            ops::i32_store(vm, 0, l26, 20u32, l21)?;
            ops::i32_store(vm, 0, l26, 24u32, l25)?;
            l27 = l26;
            l28 = 0i32;
            l29 = 0i32;
            l30 = 0i32;
            l31 = 0i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l30)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            l36 = l35;
            l37 = 0i32;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            l41 = 0i64;
            l42 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i64_store(vm, 0, l43, 0u32, l41)?;
            ops::i64_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l48 = s_i32_0;
            ops::i32_store8(vm, 0, l48, 0u32, l45)?;
            ops::i32_store(vm, 0, l48, 4u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l49)?;
            ops::i32_store(vm, 0, l52, 4u32, l51)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l38)?;
            ops::i32_store(vm, 0, l54, 4u32, l40)?;
            ops::i32_store(vm, 0, l54, 8u32, l44)?;
            ops::i32_store(vm, 0, l54, 12u32, l53)?;
            l55 = l54;
            l56 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            l59 = 0i64;
            l60 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l61 = s_i32_0;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            l62 = l61;
            l63 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l66 = s_i32_0;
            ops::i32_store8(vm, 0, l66, 0u32, l63)?;
            ops::i32_store(vm, 0, l66, 4u32, l65)?;
            l67 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, l67)?;
            ops::i32_store(vm, 0, l70, 4u32, l69)?;
            l71 = l70;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l56)?;
            ops::i32_store(vm, 0, l72, 4u32, l58)?;
            ops::i32_store(vm, 0, l72, 8u32, l62)?;
            ops::i32_store(vm, 0, l72, 12u32, l71)?;
            l73 = l72;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l37)?;
            ops::i32_store(vm, 0, l74, 4u32, l55)?;
            ops::i32_store(vm, 0, l74, 8u32, l73)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, l75)?;
            ops::i32_store(vm, 0, l78, 4u32, l77)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            l81 = l80;
            l82 = 0i32;
            l83 = 0i32;
            l84 = 0i32;
            l85 = 0i32;
            l86 = 0i32;
            l87 = 0i32;
            l88 = 0i64;
            l89 = 0i64;
            l90 = 0i64;
            l91 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i64_store(vm, 0, l92, 0u32, l90)?;
            ops::i64_store(vm, 0, l92, 8u32, l91)?;
            l93 = l92;
            l94 = 0i64;
            vm.deduct_1(host)?;
            l95 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            l97 = l96;
            l98 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l99 = s_i32_0;
            ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
            ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
            l100 = l99;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l101 = s_i32_0;
            ops::i32_store8(vm, 0, l101, 0u32, l98)?;
            ops::i32_store(vm, 0, l101, 4u32, l100)?;
            l102 = l101;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, l84)?;
            ops::i32_store8(vm, 0, l103, 4u32, l85)?;
            ops::i32_store(vm, 0, l103, 8u32, l86)?;
            ops::i32_store(vm, 0, l103, 12u32, l87)?;
            ops::i64_store(vm, 0, l103, 16u32, l88)?;
            ops::i64_store(vm, 0, l103, 24u32, l89)?;
            ops::i32_store(vm, 0, l103, 32u32, l93)?;
            ops::i32_store(vm, 0, l103, 36u32, l97)?;
            ops::i32_store(vm, 0, l103, 40u32, l102)?;
            l104 = l103;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l107 = s_i32_0;
            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
            l108 = l107;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            l111 = 0i32;
            l112 = 0i64;
            l113 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i64_store(vm, 0, l114, 0u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l116 = s_i32_0;
            ops::i32_store8(vm, 0, l116, 0u32, l111)?;
            ops::i32_store(vm, 0, l116, 4u32, l115)?;
            l117 = l116;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            l119 = l118;
            l120 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
            l122 = l121;
            l123 = 0i64;
            l124 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l125 = s_i32_0;
            ops::i64_store(vm, 0, l125, 0u32, l123)?;
            ops::i64_store(vm, 0, l125, 8u32, l124)?;
            l126 = l125;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, l120)?;
            ops::i32_store(vm, 0, l127, 4u32, l122)?;
            ops::i32_store(vm, 0, l127, 8u32, l126)?;
            l128 = l127;
            l129 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            l131 = l130;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l132 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            l133 = l132;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l136 = s_i32_0;
            ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
            ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            l139 = l138;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            l141 = l140;
            l142 = 0i64;
            l143 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l144 = s_i32_0;
            ops::i64_store(vm, 0, l144, 0u32, l142)?;
            ops::i64_store(vm, 0, l144, 8u32, l143)?;
            l145 = l144;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 64i32, host)?;
            l146 = s_i32_0;
            ops::i32_store8(vm, 0, l146, 0u32, l82)?;
            ops::i32_store8(vm, 0, l146, 1u32, l83)?;
            ops::i32_store(vm, 0, l146, 4u32, l104)?;
            ops::i32_store(vm, 0, l146, 8u32, l106)?;
            ops::i32_store(vm, 0, l146, 12u32, l108)?;
            ops::i32_store(vm, 0, l146, 16u32, l110)?;
            ops::i32_store(vm, 0, l146, 20u32, l117)?;
            ops::i32_store(vm, 0, l146, 24u32, l119)?;
            ops::i32_store(vm, 0, l146, 28u32, l128)?;
            ops::i32_store(vm, 0, l146, 32u32, l129)?;
            ops::i32_store(vm, 0, l146, 36u32, l131)?;
            ops::i32_store(vm, 0, l146, 40u32, l133)?;
            ops::i32_store(vm, 0, l146, 44u32, l135)?;
            ops::i32_store(vm, 0, l146, 48u32, l137)?;
            ops::i32_store(vm, 0, l146, 52u32, l139)?;
            ops::i32_store(vm, 0, l146, 56u32, l141)?;
            ops::i32_store(vm, 0, l146, 60u32, l145)?;
            l147 = l146;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l148 = s_i32_0;
            ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
            ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
            l149 = l148;
            l150 = 0i64;
            l151 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l152 = s_i32_0;
            ops::i64_store(vm, 0, l152, 0u32, l150)?;
            ops::i64_store(vm, 0, l152, 8u32, l151)?;
            l153 = l152;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l154 = s_i32_0;
            ops::i32_store8(vm, 0, l154, 0u32, l28)?;
            ops::i32_store8(vm, 0, l154, 1u32, l29)?;
            ops::i32_store(vm, 0, l154, 4u32, l36)?;
            ops::i32_store(vm, 0, l154, 8u32, l79)?;
            ops::i32_store(vm, 0, l154, 12u32, l81)?;
            ops::i32_store(vm, 0, l154, 16u32, l147)?;
            ops::i32_store(vm, 0, l154, 20u32, l149)?;
            ops::i32_store(vm, 0, l154, 24u32, l153)?;
            l155 = l154;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l163 = s_i32_0;
            ops::i32_store8(vm, 0, l163, 0u32, l158)?;
            ops::i32_store(vm, 0, l163, 4u32, l162)?;
            l164 = l163;
            vm.deduct_1(host)?;
            l165 = 0i32;
            l166 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l167 = s_i32_0;
            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
            ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
            l168 = l167;
            l169 = 0i64;
            l170 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l171 = s_i32_0;
            ops::i64_store(vm, 0, l171, 0u32, l169)?;
            ops::i64_store(vm, 0, l171, 8u32, l170)?;
            l172 = l171;
            l173 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l174 = s_i32_0;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            l175 = l174;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l176 = s_i32_0;
            ops::i32_store8(vm, 0, l176, 0u32, l173)?;
            ops::i32_store(vm, 0, l176, 4u32, l175)?;
            l177 = l176;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l178 = s_i32_0;
            ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
            ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
            l179 = l178;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l180 = s_i32_0;
            ops::i32_store(vm, 0, l180, 0u32, l177)?;
            ops::i32_store(vm, 0, l180, 4u32, l179)?;
            l181 = l180;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l182 = s_i32_0;
            ops::i32_store(vm, 0, l182, 0u32, l166)?;
            ops::i32_store(vm, 0, l182, 4u32, l168)?;
            ops::i32_store(vm, 0, l182, 8u32, l172)?;
            ops::i32_store(vm, 0, l182, 12u32, l181)?;
            l183 = l182;
            l184 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l185 = s_i32_0;
            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
            l186 = l185;
            l187 = 0i64;
            l188 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l189 = s_i32_0;
            ops::i64_store(vm, 0, l189, 0u32, l187)?;
            ops::i64_store(vm, 0, l189, 8u32, l188)?;
            l190 = l189;
            l191 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l192 = s_i32_0;
            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
            ops::i32_store(vm, 0, l192, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l192, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
            l193 = l192;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l194 = s_i32_0;
            ops::i32_store8(vm, 0, l194, 0u32, l191)?;
            ops::i32_store(vm, 0, l194, 4u32, l193)?;
            l195 = l194;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l196 = s_i32_0;
            ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
            ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
            l197 = l196;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l198 = s_i32_0;
            ops::i32_store(vm, 0, l198, 0u32, l195)?;
            ops::i32_store(vm, 0, l198, 4u32, l197)?;
            l199 = l198;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l200 = s_i32_0;
            ops::i32_store(vm, 0, l200, 0u32, l184)?;
            ops::i32_store(vm, 0, l200, 4u32, l186)?;
            ops::i32_store(vm, 0, l200, 8u32, l190)?;
            ops::i32_store(vm, 0, l200, 12u32, l199)?;
            l201 = l200;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l202 = s_i32_0;
            ops::i32_store(vm, 0, l202, 0u32, l165)?;
            ops::i32_store(vm, 0, l202, 4u32, l183)?;
            ops::i32_store(vm, 0, l202, 8u32, l201)?;
            l203 = l202;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l204 = s_i32_0;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            l205 = l204;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l206 = s_i32_0;
            ops::i32_store(vm, 0, l206, 0u32, l203)?;
            ops::i32_store(vm, 0, l206, 4u32, l205)?;
            l207 = l206;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l208 = s_i32_0;
            ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
            ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
            l209 = l208;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l210 = s_i32_0;
            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
            l211 = l210;
            l212 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l213 = s_i32_0;
            ops::i32_store(vm, 0, l213, 0u32, ops::i32_add(l213, 16i32))?;
            ops::i32_store(vm, 0, l213, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l213, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l213, 12u32, 1i32)?;
            l214 = l213;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l215 = s_i32_0;
            ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
            ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
            l216 = l215;
            l217 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l218 = s_i32_0;
            ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
            ops::i32_store(vm, 0, l218, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
            l219 = l218;
            l220 = 0i64;
            l221 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l222 = s_i32_0;
            ops::i64_store(vm, 0, l222, 0u32, l220)?;
            ops::i64_store(vm, 0, l222, 8u32, l221)?;
            l223 = l222;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l224 = s_i32_0;
            ops::i32_store8(vm, 0, l224, 0u32, l156)?;
            ops::i32_store8(vm, 0, l224, 1u32, l157)?;
            ops::i32_store(vm, 0, l224, 4u32, l164)?;
            ops::i32_store(vm, 0, l224, 8u32, l207)?;
            ops::i32_store(vm, 0, l224, 12u32, l209)?;
            ops::i32_store(vm, 0, l224, 16u32, l211)?;
            ops::i32_store8(vm, 0, l224, 20u32, l212)?;
            ops::i32_store(vm, 0, l224, 24u32, l214)?;
            ops::i32_store(vm, 0, l224, 28u32, l216)?;
            ops::i32_store8(vm, 0, l224, 32u32, l217)?;
            ops::i32_store(vm, 0, l224, 36u32, l219)?;
            ops::i32_store(vm, 0, l224, 40u32, l223)?;
            l225 = l224;
            l226 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l227 = s_i32_0;
            ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
            ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
            l228 = l227;
            l229 = 0i64;
            l230 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l231 = s_i32_0;
            ops::i64_store(vm, 0, l231, 0u32, l229)?;
            ops::i64_store(vm, 0, l231, 8u32, l230)?;
            l232 = l231;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l233 = s_i32_0;
            ops::i32_store8(vm, 0, l233, 0u32, l226)?;
            ops::i32_store(vm, 0, l233, 4u32, l228)?;
            ops::i32_store(vm, 0, l233, 8u32, l232)?;
            l234 = l233;
            l235 = 0i32;
            l236 = 0i32;
            l237 = 0i32;
            l238 = 0i32;
            l239 = 0i64;
            l240 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l241 = s_i32_0;
            ops::i64_store(vm, 0, l241, 0u32, l239)?;
            ops::i64_store(vm, 0, l241, 8u32, l240)?;
            l242 = l241;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l243 = s_i32_0;
            ops::i32_store8(vm, 0, l243, 0u32, l238)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l243, 4u32, l242)?;
            l244 = l243;
            l245 = 0i32;
            l246 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l247 = s_i32_0;
            ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
            ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
            l248 = l247;
            l249 = 0i64;
            l250 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l251 = s_i32_0;
            ops::i64_store(vm, 0, l251, 0u32, l249)?;
            ops::i64_store(vm, 0, l251, 8u32, l250)?;
            l252 = l251;
            l253 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l254 = s_i32_0;
            ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
            ops::i32_store(vm, 0, l254, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l254, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
            l255 = l254;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l256 = s_i32_0;
            ops::i32_store8(vm, 0, l256, 0u32, l253)?;
            ops::i32_store(vm, 0, l256, 4u32, l255)?;
            l257 = l256;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l258 = s_i32_0;
            ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
            ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
            l259 = l258;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l260 = s_i32_0;
            ops::i32_store(vm, 0, l260, 0u32, l257)?;
            ops::i32_store(vm, 0, l260, 4u32, l259)?;
            l261 = l260;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l262 = s_i32_0;
            ops::i32_store(vm, 0, l262, 0u32, l246)?;
            ops::i32_store(vm, 0, l262, 4u32, l248)?;
            ops::i32_store(vm, 0, l262, 8u32, l252)?;
            ops::i32_store(vm, 0, l262, 12u32, l261)?;
            l263 = l262;
            l264 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l265 = s_i32_0;
            ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
            ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
            l266 = l265;
            l267 = 0i64;
            l268 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l269 = s_i32_0;
            ops::i64_store(vm, 0, l269, 0u32, l267)?;
            ops::i64_store(vm, 0, l269, 8u32, l268)?;
            l270 = l269;
            l271 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l272 = s_i32_0;
            ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
            ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
            l273 = l272;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l274 = s_i32_0;
            ops::i32_store8(vm, 0, l274, 0u32, l271)?;
            ops::i32_store(vm, 0, l274, 4u32, l273)?;
            l275 = l274;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l276 = s_i32_0;
            ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
            ops::i32_store(vm, 0, l276, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l276, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
            l277 = l276;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l278 = s_i32_0;
            ops::i32_store(vm, 0, l278, 0u32, l275)?;
            ops::i32_store(vm, 0, l278, 4u32, l277)?;
            l279 = l278;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l280 = s_i32_0;
            ops::i32_store(vm, 0, l280, 0u32, l264)?;
            ops::i32_store(vm, 0, l280, 4u32, l266)?;
            ops::i32_store(vm, 0, l280, 8u32, l270)?;
            ops::i32_store(vm, 0, l280, 12u32, l279)?;
            l281 = l280;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l282 = s_i32_0;
            ops::i32_store(vm, 0, l282, 0u32, l245)?;
            ops::i32_store(vm, 0, l282, 4u32, l263)?;
            ops::i32_store(vm, 0, l282, 8u32, l281)?;
            l283 = l282;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l284 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
            ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
            l285 = l284;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l286 = s_i32_0;
            ops::i32_store(vm, 0, l286, 0u32, l283)?;
            ops::i32_store(vm, 0, l286, 4u32, l285)?;
            l287 = l286;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l288 = s_i32_0;
            ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
            ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
            l289 = l288;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l290 = s_i32_0;
            ops::i32_store(vm, 0, l290, 0u32, ops::i32_add(l290, 16i32))?;
            ops::i32_store(vm, 0, l290, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l290, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l290, 12u32, 1i32)?;
            l291 = l290;
            l292 = 0i64;
            l293 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l294 = s_i32_0;
            ops::i64_store(vm, 0, l294, 0u32, l292)?;
            ops::i64_store(vm, 0, l294, 8u32, l293)?;
            l295 = l294;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l296 = s_i32_0;
            ops::i32_store8(vm, 0, l296, 0u32, l235)?;
            ops::i32_store8(vm, 0, l296, 1u32, l236)?;
            ops::i32_store8(vm, 0, l296, 2u32, l237)?;
            ops::i32_store(vm, 0, l296, 4u32, l244)?;
            ops::i32_store(vm, 0, l296, 8u32, l287)?;
            ops::i32_store(vm, 0, l296, 12u32, l289)?;
            ops::i32_store(vm, 0, l296, 16u32, l291)?;
            ops::i32_store(vm, 0, l296, 20u32, l295)?;
            l297 = l296;
            l298 = 0i32;
            l299 = 0i32;
            l300 = 0i32;
            l301 = 0i64;
            l302 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l303 = s_i32_0;
            ops::i64_store(vm, 0, l303, 0u32, l301)?;
            ops::i64_store(vm, 0, l303, 8u32, l302)?;
            l304 = l303;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l305 = s_i32_0;
            ops::i32_store8(vm, 0, l305, 0u32, l300)?;
            ops::i32_store(vm, 0, l305, 4u32, l304)?;
            l306 = l305;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l307 = s_i32_0;
            ops::i32_store(vm, 0, l307, 0u32, ops::i32_add(l307, 16i32))?;
            ops::i32_store(vm, 0, l307, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l307, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l307, 12u32, 1i32)?;
            l308 = l307;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l309 = s_i32_0;
            ops::i32_store(vm, 0, l309, 0u32, ops::i32_add(l309, 16i32))?;
            ops::i32_store(vm, 0, l309, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l309, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l309, 12u32, 1i32)?;
            l310 = l309;
            l311 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l312 = s_i32_0;
            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
            ops::i32_store(vm, 0, l312, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l312, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
            l313 = l312;
            l314 = 0i64;
            l315 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l316 = s_i32_0;
            ops::i64_store(vm, 0, l316, 0u32, l314)?;
            ops::i64_store(vm, 0, l316, 8u32, l315)?;
            l317 = l316;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l318 = s_i32_0;
            ops::i32_store8(vm, 0, l318, 0u32, l298)?;
            ops::i32_store8(vm, 0, l318, 1u32, l299)?;
            ops::i32_store(vm, 0, l318, 4u32, l306)?;
            ops::i32_store(vm, 0, l318, 8u32, l308)?;
            ops::i32_store(vm, 0, l318, 12u32, l310)?;
            ops::i32_store8(vm, 0, l318, 16u32, l311)?;
            ops::i32_store(vm, 0, l318, 20u32, l313)?;
            ops::i32_store(vm, 0, l318, 24u32, l317)?;
            l319 = l318;
            l320 = 0i32;
            l321 = 0i32;
            l322 = 0i32;
            l323 = 0i64;
            l324 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l325 = s_i32_0;
            ops::i64_store(vm, 0, l325, 0u32, l323)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l325, 8u32, l324)?;
            l326 = l325;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l327 = s_i32_0;
            ops::i32_store8(vm, 0, l327, 0u32, l322)?;
            ops::i32_store(vm, 0, l327, 4u32, l326)?;
            l328 = l327;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l329 = s_i32_0;
            ops::i32_store(vm, 0, l329, 0u32, ops::i32_add(l329, 16i32))?;
            ops::i32_store(vm, 0, l329, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l329, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l329, 12u32, 1i32)?;
            l330 = l329;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l331 = s_i32_0;
            ops::i32_store(vm, 0, l331, 0u32, ops::i32_add(l331, 16i32))?;
            ops::i32_store(vm, 0, l331, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l331, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l331, 12u32, 1i32)?;
            l332 = l331;
            l333 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l334 = s_i32_0;
            ops::i32_store(vm, 0, l334, 0u32, ops::i32_add(l334, 16i32))?;
            ops::i32_store(vm, 0, l334, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l334, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l334, 12u32, 1i32)?;
            l335 = l334;
            l336 = 0i64;
            l337 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l338 = s_i32_0;
            ops::i64_store(vm, 0, l338, 0u32, l336)?;
            ops::i64_store(vm, 0, l338, 8u32, l337)?;
            l339 = l338;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l340 = s_i32_0;
            ops::i32_store8(vm, 0, l340, 0u32, l320)?;
            ops::i32_store8(vm, 0, l340, 1u32, l321)?;
            ops::i32_store(vm, 0, l340, 4u32, l328)?;
            ops::i32_store(vm, 0, l340, 8u32, l330)?;
            ops::i32_store(vm, 0, l340, 12u32, l332)?;
            ops::i32_store8(vm, 0, l340, 16u32, l333)?;
            ops::i32_store(vm, 0, l340, 20u32, l335)?;
            ops::i32_store(vm, 0, l340, 24u32, l339)?;
            l341 = l340;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l342 = s_i32_0;
            ops::i32_store(vm, 0, l342, 0u32, l5)?;
            ops::i32_store(vm, 0, l342, 4u32, l27)?;
            ops::i32_store(vm, 0, l342, 8u32, l155)?;
            ops::i32_store(vm, 0, l342, 12u32, l225)?;
            ops::i32_store(vm, 0, l342, 16u32, l234)?;
            ops::i32_store(vm, 0, l342, 20u32, l297)?;
            ops::i32_store(vm, 0, l342, 24u32, l319)?;
            ops::i32_store(vm, 0, l342, 28u32, l341)?;
            l343 = l342;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
            l344 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l345 = s_i32_0;
            ops::i32_store8(vm, 0, l345, 0u32, l4)?;
            ops::i32_store(vm, 0, l345, 4u32, l343)?;
            ops::i32_store8(vm, 0, l345, 8u32, l344)?;
            l346 = l345;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l346);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l347 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l347, 8u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l347, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i32_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l1, s_i32_3, host)?;
    l348 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l348, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l349 = 0i32;
            l350 = 0i32;
            l351 = 0i32;
            l352 = 0i32;
            l353 = 0i32;
            l354 = 0i64;
            l355 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l356 = s_i32_0;
            ops::i64_store(vm, 0, l356, 0u32, l354)?;
            ops::i64_store(vm, 0, l356, 8u32, l355)?;
            l357 = l356;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l358 = s_i32_0;
            ops::i32_store8(vm, 0, l358, 0u32, l353)?;
            ops::i32_store(vm, 0, l358, 4u32, l357)?;
            l359 = l358;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l360 = s_i32_0;
            ops::i32_store(vm, 0, l360, 0u32, ops::i32_add(l360, 16i32))?;
            ops::i32_store(vm, 0, l360, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l360, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l360, 12u32, 1i32)?;
            l361 = l360;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l362 = s_i32_0;
            ops::i32_store(vm, 0, l362, 0u32, ops::i32_add(l362, 16i32))?;
            ops::i32_store(vm, 0, l362, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l362, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l362, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l363 = l362;
            l364 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l365 = s_i32_0;
            ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
            ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
            l366 = l365;
            l367 = 0i64;
            l368 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l369 = s_i32_0;
            ops::i64_store(vm, 0, l369, 0u32, l367)?;
            ops::i64_store(vm, 0, l369, 8u32, l368)?;
            l370 = l369;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l371 = s_i32_0;
            ops::i32_store8(vm, 0, l371, 0u32, l351)?;
            ops::i32_store8(vm, 0, l371, 1u32, l352)?;
            ops::i32_store(vm, 0, l371, 4u32, l359)?;
            ops::i32_store(vm, 0, l371, 8u32, l361)?;
            ops::i32_store(vm, 0, l371, 12u32, l363)?;
            ops::i32_store8(vm, 0, l371, 16u32, l364)?;
            ops::i32_store(vm, 0, l371, 20u32, l366)?;
            ops::i32_store(vm, 0, l371, 24u32, l370)?;
            l372 = l371;
            l373 = 0i32;
            l374 = 0i32;
            l375 = 0i32;
            l376 = 0i64;
            l377 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l378 = s_i32_0;
            ops::i64_store(vm, 0, l378, 0u32, l376)?;
            ops::i64_store(vm, 0, l378, 8u32, l377)?;
            l379 = l378;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l380 = s_i32_0;
            ops::i32_store8(vm, 0, l380, 0u32, l375)?;
            ops::i32_store(vm, 0, l380, 4u32, l379)?;
            l381 = l380;
            l382 = 0i32;
            l383 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l384 = s_i32_0;
            ops::i32_store(vm, 0, l384, 0u32, ops::i32_add(l384, 16i32))?;
            ops::i32_store(vm, 0, l384, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l384, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l384, 12u32, 1i32)?;
            l385 = l384;
            l386 = 0i64;
            l387 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l388 = s_i32_0;
            ops::i64_store(vm, 0, l388, 0u32, l386)?;
            ops::i64_store(vm, 0, l388, 8u32, l387)?;
            l389 = l388;
            l390 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l391 = s_i32_0;
            ops::i32_store(vm, 0, l391, 0u32, ops::i32_add(l391, 16i32))?;
            ops::i32_store(vm, 0, l391, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l391, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l391, 12u32, 1i32)?;
            l392 = l391;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l393 = s_i32_0;
            ops::i32_store8(vm, 0, l393, 0u32, l390)?;
            ops::i32_store(vm, 0, l393, 4u32, l392)?;
            l394 = l393;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l395 = s_i32_0;
            ops::i32_store(vm, 0, l395, 0u32, ops::i32_add(l395, 16i32))?;
            ops::i32_store(vm, 0, l395, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l395, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l395, 12u32, 1i32)?;
            l396 = l395;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l397 = s_i32_0;
            ops::i32_store(vm, 0, l397, 0u32, l394)?;
            ops::i32_store(vm, 0, l397, 4u32, l396)?;
            l398 = l397;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l399 = s_i32_0;
            ops::i32_store(vm, 0, l399, 0u32, l383)?;
            ops::i32_store(vm, 0, l399, 4u32, l385)?;
            ops::i32_store(vm, 0, l399, 8u32, l389)?;
            ops::i32_store(vm, 0, l399, 12u32, l398)?;
            l400 = l399;
            l401 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l402 = s_i32_0;
            ops::i32_store(vm, 0, l402, 0u32, ops::i32_add(l402, 16i32))?;
            ops::i32_store(vm, 0, l402, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l402, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l402, 12u32, 1i32)?;
            l403 = l402;
            l404 = 0i64;
            l405 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l406 = s_i32_0;
            ops::i64_store(vm, 0, l406, 0u32, l404)?;
            ops::i64_store(vm, 0, l406, 8u32, l405)?;
            l407 = l406;
            l408 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l409 = s_i32_0;
            ops::i32_store(vm, 0, l409, 0u32, ops::i32_add(l409, 16i32))?;
            ops::i32_store(vm, 0, l409, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l409, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l409, 12u32, 1i32)?;
            l410 = l409;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l411 = s_i32_0;
            ops::i32_store8(vm, 0, l411, 0u32, l408)?;
            ops::i32_store(vm, 0, l411, 4u32, l410)?;
            l412 = l411;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l413 = s_i32_0;
            ops::i32_store(vm, 0, l413, 0u32, ops::i32_add(l413, 16i32))?;
            ops::i32_store(vm, 0, l413, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l413, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l413, 12u32, 1i32)?;
            l414 = l413;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l415 = s_i32_0;
            ops::i32_store(vm, 0, l415, 0u32, l412)?;
            ops::i32_store(vm, 0, l415, 4u32, l414)?;
            l416 = l415;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l417 = s_i32_0;
            ops::i32_store(vm, 0, l417, 0u32, l401)?;
            ops::i32_store(vm, 0, l417, 4u32, l403)?;
            ops::i32_store(vm, 0, l417, 8u32, l407)?;
            ops::i32_store(vm, 0, l417, 12u32, l416)?;
            l418 = l417;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l419 = s_i32_0;
            ops::i32_store(vm, 0, l419, 0u32, l382)?;
            ops::i32_store(vm, 0, l419, 4u32, l400)?;
            ops::i32_store(vm, 0, l419, 8u32, l418)?;
            l420 = l419;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l421 = s_i32_0;
            ops::i32_store(vm, 0, l421, 0u32, ops::i32_add(l421, 16i32))?;
            ops::i32_store(vm, 0, l421, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 12u32, 1i32)?;
            l422 = l421;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l423 = s_i32_0;
            ops::i32_store(vm, 0, l423, 0u32, l420)?;
            ops::i32_store(vm, 0, l423, 4u32, l422)?;
            l424 = l423;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l425 = s_i32_0;
            ops::i32_store(vm, 0, l425, 0u32, ops::i32_add(l425, 16i32))?;
            ops::i32_store(vm, 0, l425, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l425, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l425, 12u32, 1i32)?;
            l426 = l425;
            l427 = 0i32;
            l428 = 0i32;
            l429 = 0i32;
            l430 = 0i32;
            l431 = 0i32;
            l432 = 0i32;
            l433 = 0i64;
            l434 = 0i64;
            l435 = 0i64;
            l436 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l437 = s_i32_0;
            ops::i64_store(vm, 0, l437, 0u32, l435)?;
            ops::i64_store(vm, 0, l437, 8u32, l436)?;
            l438 = l437;
            l439 = 0i64;
            l440 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l441 = s_i32_0;
            ops::i64_store(vm, 0, l441, 0u32, l439)?;
            ops::i64_store(vm, 0, l441, 8u32, l440)?;
            l442 = l441;
            l443 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l444 = s_i32_0;
            ops::i32_store(vm, 0, l444, 0u32, ops::i32_add(l444, 16i32))?;
            ops::i32_store(vm, 0, l444, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l444, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l444, 12u32, 1i32)?;
            l445 = l444;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l446 = s_i32_0;
            ops::i32_store8(vm, 0, l446, 0u32, l443)?;
            ops::i32_store(vm, 0, l446, 4u32, l445)?;
            l447 = l446;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l448 = s_i32_0;
            ops::i32_store(vm, 0, l448, 0u32, l429)?;
            ops::i32_store8(vm, 0, l448, 4u32, l430)?;
            ops::i32_store(vm, 0, l448, 8u32, l431)?;
            ops::i32_store(vm, 0, l448, 12u32, l432)?;
            ops::i64_store(vm, 0, l448, 16u32, l433)?;
            ops::i64_store(vm, 0, l448, 24u32, l434)?;
            ops::i32_store(vm, 0, l448, 32u32, l438)?;
            ops::i32_store(vm, 0, l448, 36u32, l442)?;
            ops::i32_store(vm, 0, l448, 40u32, l447)?;
            l449 = l448;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l450 = s_i32_0;
            ops::i32_store(vm, 0, l450, 0u32, ops::i32_add(l450, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l450, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l450, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l450, 12u32, 1i32)?;
            l451 = l450;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l452 = s_i32_0;
            ops::i32_store(vm, 0, l452, 0u32, ops::i32_add(l452, 16i32))?;
            ops::i32_store(vm, 0, l452, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 12u32, 1i32)?;
            l453 = l452;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l454 = s_i32_0;
            ops::i32_store(vm, 0, l454, 0u32, ops::i32_add(l454, 16i32))?;
            ops::i32_store(vm, 0, l454, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 12u32, 1i32)?;
            l455 = l454;
            l456 = 0i32;
            l457 = 0i64;
            l458 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l459 = s_i32_0;
            ops::i64_store(vm, 0, l459, 0u32, l457)?;
            ops::i64_store(vm, 0, l459, 8u32, l458)?;
            l460 = l459;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l461 = s_i32_0;
            ops::i32_store8(vm, 0, l461, 0u32, l456)?;
            ops::i32_store(vm, 0, l461, 4u32, l460)?;
            l462 = l461;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l463 = s_i32_0;
            ops::i32_store(vm, 0, l463, 0u32, ops::i32_add(l463, 16i32))?;
            ops::i32_store(vm, 0, l463, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 12u32, 1i32)?;
            l464 = l463;
            l465 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l466 = s_i32_0;
            ops::i32_store(vm, 0, l466, 0u32, ops::i32_add(l466, 16i32))?;
            ops::i32_store(vm, 0, l466, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l466, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l466, 12u32, 1i32)?;
            l467 = l466;
            l468 = 0i64;
            l469 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l470 = s_i32_0;
            ops::i64_store(vm, 0, l470, 0u32, l468)?;
            ops::i64_store(vm, 0, l470, 8u32, l469)?;
            l471 = l470;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l472 = s_i32_0;
            ops::i32_store(vm, 0, l472, 0u32, l465)?;
            ops::i32_store(vm, 0, l472, 4u32, l467)?;
            ops::i32_store(vm, 0, l472, 8u32, l471)?;
            l473 = l472;
            l474 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l475 = s_i32_0;
            ops::i32_store(vm, 0, l475, 0u32, ops::i32_add(l475, 16i32))?;
            ops::i32_store(vm, 0, l475, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l475, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l475, 12u32, 1i32)?;
            l476 = l475;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l477 = s_i32_0;
            ops::i32_store(vm, 0, l477, 0u32, ops::i32_add(l477, 16i32))?;
            ops::i32_store(vm, 0, l477, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 12u32, 1i32)?;
            l478 = l477;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l479 = s_i32_0;
            ops::i32_store(vm, 0, l479, 0u32, ops::i32_add(l479, 16i32))?;
            ops::i32_store(vm, 0, l479, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l479, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l479, 12u32, 1i32)?;
            l480 = l479;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l481 = s_i32_0;
            ops::i32_store(vm, 0, l481, 0u32, ops::i32_add(l481, 16i32))?;
            ops::i32_store(vm, 0, l481, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 12u32, 1i32)?;
            l482 = l481;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l483 = s_i32_0;
            ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
            ops::i32_store(vm, 0, l483, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
            l484 = l483;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l485 = s_i32_0;
            ops::i32_store(vm, 0, l485, 0u32, ops::i32_add(l485, 16i32))?;
            ops::i32_store(vm, 0, l485, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l485, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l485, 12u32, 1i32)?;
            l486 = l485;
            l487 = 0i64;
            l488 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l489 = s_i32_0;
            ops::i64_store(vm, 0, l489, 0u32, l487)?;
            ops::i64_store(vm, 0, l489, 8u32, l488)?;
            l490 = l489;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 64i32, host)?;
            l491 = s_i32_0;
            ops::i32_store8(vm, 0, l491, 0u32, l427)?;
            ops::i32_store8(vm, 0, l491, 1u32, l428)?;
            ops::i32_store(vm, 0, l491, 4u32, l449)?;
            ops::i32_store(vm, 0, l491, 8u32, l451)?;
            ops::i32_store(vm, 0, l491, 12u32, l453)?;
            ops::i32_store(vm, 0, l491, 16u32, l455)?;
            ops::i32_store(vm, 0, l491, 20u32, l462)?;
            ops::i32_store(vm, 0, l491, 24u32, l464)?;
            ops::i32_store(vm, 0, l491, 28u32, l473)?;
            ops::i32_store(vm, 0, l491, 32u32, l474)?;
            ops::i32_store(vm, 0, l491, 36u32, l476)?;
            ops::i32_store(vm, 0, l491, 40u32, l478)?;
            ops::i32_store(vm, 0, l491, 44u32, l480)?;
            ops::i32_store(vm, 0, l491, 48u32, l482)?;
            ops::i32_store(vm, 0, l491, 52u32, l484)?;
            ops::i32_store(vm, 0, l491, 56u32, l486)?;
            ops::i32_store(vm, 0, l491, 60u32, l490)?;
            l492 = l491;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l493 = s_i32_0;
            ops::i32_store(vm, 0, l493, 0u32, ops::i32_add(l493, 16i32))?;
            ops::i32_store(vm, 0, l493, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l493, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l493, 12u32, 1i32)?;
            l494 = l493;
            l495 = 0i64;
            l496 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l497 = s_i32_0;
            ops::i64_store(vm, 0, l497, 0u32, l495)?;
            ops::i64_store(vm, 0, l497, 8u32, l496)?;
            l498 = l497;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l499 = s_i32_0;
            ops::i32_store8(vm, 0, l499, 0u32, l373)?;
            ops::i32_store8(vm, 0, l499, 1u32, l374)?;
            ops::i32_store(vm, 0, l499, 4u32, l381)?;
            ops::i32_store(vm, 0, l499, 8u32, l424)?;
            ops::i32_store(vm, 0, l499, 12u32, l426)?;
            ops::i32_store(vm, 0, l499, 16u32, l492)?;
            ops::i32_store(vm, 0, l499, 20u32, l494)?;
            ops::i32_store(vm, 0, l499, 24u32, l498)?;
            l500 = l499;
            l501 = 0i32;
            l502 = 0i32;
            l503 = 0i32;
            l504 = 0i64;
            l505 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l506 = s_i32_0;
            ops::i64_store(vm, 0, l506, 0u32, l504)?;
            ops::i64_store(vm, 0, l506, 8u32, l505)?;
            l507 = l506;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l508 = s_i32_0;
            ops::i32_store8(vm, 0, l508, 0u32, l503)?;
            ops::i32_store(vm, 0, l508, 4u32, l507)?;
            l509 = l508;
            l510 = 0i32;
            l511 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l512 = s_i32_0;
            ops::i32_store(vm, 0, l512, 0u32, ops::i32_add(l512, 16i32))?;
            ops::i32_store(vm, 0, l512, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l512, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l512, 12u32, 1i32)?;
            l513 = l512;
            l514 = 0i64;
            l515 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l516 = s_i32_0;
            ops::i64_store(vm, 0, l516, 0u32, l514)?;
            ops::i64_store(vm, 0, l516, 8u32, l515)?;
            l517 = l516;
            l518 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l519 = s_i32_0;
            ops::i32_store(vm, 0, l519, 0u32, ops::i32_add(l519, 16i32))?;
            ops::i32_store(vm, 0, l519, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l519, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l519, 12u32, 1i32)?;
            l520 = l519;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l521 = s_i32_0;
            ops::i32_store8(vm, 0, l521, 0u32, l518)?;
            ops::i32_store(vm, 0, l521, 4u32, l520)?;
            l522 = l521;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l523 = s_i32_0;
            ops::i32_store(vm, 0, l523, 0u32, ops::i32_add(l523, 16i32))?;
            ops::i32_store(vm, 0, l523, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l523, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l523, 12u32, 1i32)?;
            l524 = l523;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l525 = s_i32_0;
            ops::i32_store(vm, 0, l525, 0u32, l522)?;
            ops::i32_store(vm, 0, l525, 4u32, l524)?;
            l526 = l525;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l527 = s_i32_0;
            ops::i32_store(vm, 0, l527, 0u32, l511)?;
            ops::i32_store(vm, 0, l527, 4u32, l513)?;
            ops::i32_store(vm, 0, l527, 8u32, l517)?;
            ops::i32_store(vm, 0, l527, 12u32, l526)?;
            l528 = l527;
            l529 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l530 = s_i32_0;
            ops::i32_store(vm, 0, l530, 0u32, ops::i32_add(l530, 16i32))?;
            ops::i32_store(vm, 0, l530, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l530, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l530, 12u32, 1i32)?;
            l531 = l530;
            l532 = 0i64;
            l533 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l534 = s_i32_0;
            ops::i64_store(vm, 0, l534, 0u32, l532)?;
            ops::i64_store(vm, 0, l534, 8u32, l533)?;
            l535 = l534;
            l536 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l537 = s_i32_0;
            ops::i32_store(vm, 0, l537, 0u32, ops::i32_add(l537, 16i32))?;
            ops::i32_store(vm, 0, l537, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l537, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l537, 12u32, 1i32)?;
            l538 = l537;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l539 = s_i32_0;
            ops::i32_store8(vm, 0, l539, 0u32, l536)?;
            ops::i32_store(vm, 0, l539, 4u32, l538)?;
            l540 = l539;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l541 = s_i32_0;
            ops::i32_store(vm, 0, l541, 0u32, ops::i32_add(l541, 16i32))?;
            ops::i32_store(vm, 0, l541, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l541, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l541, 12u32, 1i32)?;
            l542 = l541;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l543 = s_i32_0;
            ops::i32_store(vm, 0, l543, 0u32, l540)?;
            ops::i32_store(vm, 0, l543, 4u32, l542)?;
            l544 = l543;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l545 = s_i32_0;
            ops::i32_store(vm, 0, l545, 0u32, l529)?;
            ops::i32_store(vm, 0, l545, 4u32, l531)?;
            ops::i32_store(vm, 0, l545, 8u32, l535)?;
            ops::i32_store(vm, 0, l545, 12u32, l544)?;
            l546 = l545;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l547 = s_i32_0;
            ops::i32_store(vm, 0, l547, 0u32, l510)?;
            ops::i32_store(vm, 0, l547, 4u32, l528)?;
            ops::i32_store(vm, 0, l547, 8u32, l546)?;
            l548 = l547;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l549 = s_i32_0;
            ops::i32_store(vm, 0, l549, 0u32, ops::i32_add(l549, 16i32))?;
            ops::i32_store(vm, 0, l549, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 12u32, 1i32)?;
            l550 = l549;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l551 = s_i32_0;
            ops::i32_store(vm, 0, l551, 0u32, l548)?;
            ops::i32_store(vm, 0, l551, 4u32, l550)?;
            l552 = l551;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l553 = s_i32_0;
            ops::i32_store(vm, 0, l553, 0u32, ops::i32_add(l553, 16i32))?;
            ops::i32_store(vm, 0, l553, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l553, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l553, 12u32, 1i32)?;
            l554 = l553;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l555 = s_i32_0;
            ops::i32_store(vm, 0, l555, 0u32, ops::i32_add(l555, 16i32))?;
            ops::i32_store(vm, 0, l555, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l555, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l555, 12u32, 1i32)?;
            l556 = l555;
            l557 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l558 = s_i32_0;
            ops::i32_store(vm, 0, l558, 0u32, ops::i32_add(l558, 16i32))?;
            ops::i32_store(vm, 0, l558, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l558, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l558, 12u32, 1i32)?;
            l559 = l558;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l560 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l560, 0u32, ops::i32_add(l560, 16i32))?;
            ops::i32_store(vm, 0, l560, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l560, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l560, 12u32, 1i32)?;
            l561 = l560;
            l562 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l563 = s_i32_0;
            ops::i32_store(vm, 0, l563, 0u32, ops::i32_add(l563, 16i32))?;
            ops::i32_store(vm, 0, l563, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l563, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l563, 12u32, 1i32)?;
            l564 = l563;
            l565 = 0i64;
            l566 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l567 = s_i32_0;
            ops::i64_store(vm, 0, l567, 0u32, l565)?;
            ops::i64_store(vm, 0, l567, 8u32, l566)?;
            l568 = l567;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l569 = s_i32_0;
            ops::i32_store8(vm, 0, l569, 0u32, l501)?;
            ops::i32_store8(vm, 0, l569, 1u32, l502)?;
            ops::i32_store(vm, 0, l569, 4u32, l509)?;
            ops::i32_store(vm, 0, l569, 8u32, l552)?;
            ops::i32_store(vm, 0, l569, 12u32, l554)?;
            ops::i32_store(vm, 0, l569, 16u32, l556)?;
            ops::i32_store8(vm, 0, l569, 20u32, l557)?;
            ops::i32_store(vm, 0, l569, 24u32, l559)?;
            ops::i32_store(vm, 0, l569, 28u32, l561)?;
            ops::i32_store8(vm, 0, l569, 32u32, l562)?;
            ops::i32_store(vm, 0, l569, 36u32, l564)?;
            ops::i32_store(vm, 0, l569, 40u32, l568)?;
            l570 = l569;
            l571 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l572 = s_i32_0;
            ops::i32_store(vm, 0, l572, 0u32, ops::i32_add(l572, 16i32))?;
            ops::i32_store(vm, 0, l572, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l572, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l572, 12u32, 1i32)?;
            l573 = l572;
            l574 = 0i64;
            l575 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l576 = s_i32_0;
            ops::i64_store(vm, 0, l576, 0u32, l574)?;
            ops::i64_store(vm, 0, l576, 8u32, l575)?;
            l577 = l576;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l578 = s_i32_0;
            ops::i32_store8(vm, 0, l578, 0u32, l571)?;
            ops::i32_store(vm, 0, l578, 4u32, l573)?;
            ops::i32_store(vm, 0, l578, 8u32, l577)?;
            l579 = l578;
            l580 = 0i32;
            l581 = 0i32;
            l582 = 0i32;
            l583 = 0i32;
            l584 = 0i64;
            l585 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l586 = s_i32_0;
            ops::i64_store(vm, 0, l586, 0u32, l584)?;
            ops::i64_store(vm, 0, l586, 8u32, l585)?;
            l587 = l586;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l588 = s_i32_0;
            ops::i32_store8(vm, 0, l588, 0u32, l583)?;
            ops::i32_store(vm, 0, l588, 4u32, l587)?;
            l589 = l588;
            l590 = 0i32;
            l591 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l592 = s_i32_0;
            ops::i32_store(vm, 0, l592, 0u32, ops::i32_add(l592, 16i32))?;
            ops::i32_store(vm, 0, l592, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l592, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l592, 12u32, 1i32)?;
            l593 = l592;
            l594 = 0i64;
            l595 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l596 = s_i32_0;
            ops::i64_store(vm, 0, l596, 0u32, l594)?;
            ops::i64_store(vm, 0, l596, 8u32, l595)?;
            l597 = l596;
            l598 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l599 = s_i32_0;
            ops::i32_store(vm, 0, l599, 0u32, ops::i32_add(l599, 16i32))?;
            ops::i32_store(vm, 0, l599, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l599, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l599, 12u32, 1i32)?;
            l600 = l599;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l601 = s_i32_0;
            ops::i32_store8(vm, 0, l601, 0u32, l598)?;
            ops::i32_store(vm, 0, l601, 4u32, l600)?;
            l602 = l601;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l603 = s_i32_0;
            ops::i32_store(vm, 0, l603, 0u32, ops::i32_add(l603, 16i32))?;
            ops::i32_store(vm, 0, l603, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l603, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l603, 12u32, 1i32)?;
            l604 = l603;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l605 = s_i32_0;
            ops::i32_store(vm, 0, l605, 0u32, l602)?;
            ops::i32_store(vm, 0, l605, 4u32, l604)?;
            l606 = l605;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l607 = s_i32_0;
            ops::i32_store(vm, 0, l607, 0u32, l591)?;
            ops::i32_store(vm, 0, l607, 4u32, l593)?;
            ops::i32_store(vm, 0, l607, 8u32, l597)?;
            ops::i32_store(vm, 0, l607, 12u32, l606)?;
            l608 = l607;
            l609 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l610 = s_i32_0;
            ops::i32_store(vm, 0, l610, 0u32, ops::i32_add(l610, 16i32))?;
            ops::i32_store(vm, 0, l610, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l610, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l610, 12u32, 1i32)?;
            l611 = l610;
            l612 = 0i64;
            l613 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l614 = s_i32_0;
            ops::i64_store(vm, 0, l614, 0u32, l612)?;
            ops::i64_store(vm, 0, l614, 8u32, l613)?;
            l615 = l614;
            l616 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l617 = s_i32_0;
            ops::i32_store(vm, 0, l617, 0u32, ops::i32_add(l617, 16i32))?;
            ops::i32_store(vm, 0, l617, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l617, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l617, 12u32, 1i32)?;
            l618 = l617;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l619 = s_i32_0;
            ops::i32_store8(vm, 0, l619, 0u32, l616)?;
            ops::i32_store(vm, 0, l619, 4u32, l618)?;
            l620 = l619;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l621 = s_i32_0;
            ops::i32_store(vm, 0, l621, 0u32, ops::i32_add(l621, 16i32))?;
            ops::i32_store(vm, 0, l621, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l621, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l621, 12u32, 1i32)?;
            l622 = l621;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l623 = s_i32_0;
            ops::i32_store(vm, 0, l623, 0u32, l620)?;
            ops::i32_store(vm, 0, l623, 4u32, l622)?;
            l624 = l623;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l625 = s_i32_0;
            ops::i32_store(vm, 0, l625, 0u32, l609)?;
            ops::i32_store(vm, 0, l625, 4u32, l611)?;
            ops::i32_store(vm, 0, l625, 8u32, l615)?;
            ops::i32_store(vm, 0, l625, 12u32, l624)?;
            l626 = l625;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l627 = s_i32_0;
            ops::i32_store(vm, 0, l627, 0u32, l590)?;
            ops::i32_store(vm, 0, l627, 4u32, l608)?;
            ops::i32_store(vm, 0, l627, 8u32, l626)?;
            l628 = l627;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l629 = s_i32_0;
            ops::i32_store(vm, 0, l629, 0u32, ops::i32_add(l629, 16i32))?;
            ops::i32_store(vm, 0, l629, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l629, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l629, 12u32, 1i32)?;
            l630 = l629;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l631 = s_i32_0;
            ops::i32_store(vm, 0, l631, 0u32, l628)?;
            ops::i32_store(vm, 0, l631, 4u32, l630)?;
            l632 = l631;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l633 = s_i32_0;
            ops::i32_store(vm, 0, l633, 0u32, ops::i32_add(l633, 16i32))?;
            ops::i32_store(vm, 0, l633, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l633, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l633, 12u32, 1i32)?;
            l634 = l633;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l635 = s_i32_0;
            ops::i32_store(vm, 0, l635, 0u32, ops::i32_add(l635, 16i32))?;
            ops::i32_store(vm, 0, l635, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l635, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l635, 12u32, 1i32)?;
            l636 = l635;
            l637 = 0i64;
            l638 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l639 = s_i32_0;
            ops::i64_store(vm, 0, l639, 0u32, l637)?;
            ops::i64_store(vm, 0, l639, 8u32, l638)?;
            l640 = l639;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l641 = s_i32_0;
            ops::i32_store8(vm, 0, l641, 0u32, l580)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l641, 1u32, l581)?;
            ops::i32_store8(vm, 0, l641, 2u32, l582)?;
            ops::i32_store(vm, 0, l641, 4u32, l589)?;
            ops::i32_store(vm, 0, l641, 8u32, l632)?;
            ops::i32_store(vm, 0, l641, 12u32, l634)?;
            ops::i32_store(vm, 0, l641, 16u32, l636)?;
            ops::i32_store(vm, 0, l641, 20u32, l640)?;
            l642 = l641;
            l643 = 0i32;
            l644 = 0i32;
            l645 = 0i32;
            l646 = 0i64;
            l647 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l648 = s_i32_0;
            ops::i64_store(vm, 0, l648, 0u32, l646)?;
            ops::i64_store(vm, 0, l648, 8u32, l647)?;
            l649 = l648;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l650 = s_i32_0;
            ops::i32_store8(vm, 0, l650, 0u32, l645)?;
            ops::i32_store(vm, 0, l650, 4u32, l649)?;
            l651 = l650;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l652 = s_i32_0;
            ops::i32_store(vm, 0, l652, 0u32, ops::i32_add(l652, 16i32))?;
            ops::i32_store(vm, 0, l652, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l652, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l652, 12u32, 1i32)?;
            l653 = l652;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l654 = s_i32_0;
            ops::i32_store(vm, 0, l654, 0u32, ops::i32_add(l654, 16i32))?;
            ops::i32_store(vm, 0, l654, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l654, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l654, 12u32, 1i32)?;
            l655 = l654;
            l656 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l657 = s_i32_0;
            ops::i32_store(vm, 0, l657, 0u32, ops::i32_add(l657, 16i32))?;
            ops::i32_store(vm, 0, l657, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l657, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l657, 12u32, 1i32)?;
            l658 = l657;
            l659 = 0i64;
            l660 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l661 = s_i32_0;
            ops::i64_store(vm, 0, l661, 0u32, l659)?;
            ops::i64_store(vm, 0, l661, 8u32, l660)?;
            l662 = l661;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l663 = s_i32_0;
            ops::i32_store8(vm, 0, l663, 0u32, l643)?;
            ops::i32_store8(vm, 0, l663, 1u32, l644)?;
            ops::i32_store(vm, 0, l663, 4u32, l651)?;
            ops::i32_store(vm, 0, l663, 8u32, l653)?;
            ops::i32_store(vm, 0, l663, 12u32, l655)?;
            ops::i32_store8(vm, 0, l663, 16u32, l656)?;
            ops::i32_store(vm, 0, l663, 20u32, l658)?;
            ops::i32_store(vm, 0, l663, 24u32, l662)?;
            l664 = l663;
            l665 = 0i32;
            l666 = 0i32;
            l667 = 0i32;
            l668 = 0i64;
            l669 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l670 = s_i32_0;
            ops::i64_store(vm, 0, l670, 0u32, l668)?;
            ops::i64_store(vm, 0, l670, 8u32, l669)?;
            l671 = l670;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l672 = s_i32_0;
            ops::i32_store8(vm, 0, l672, 0u32, l667)?;
            ops::i32_store(vm, 0, l672, 4u32, l671)?;
            l673 = l672;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l674 = s_i32_0;
            ops::i32_store(vm, 0, l674, 0u32, ops::i32_add(l674, 16i32))?;
            ops::i32_store(vm, 0, l674, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l674, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l674, 12u32, 1i32)?;
            l675 = l674;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l676 = s_i32_0;
            ops::i32_store(vm, 0, l676, 0u32, ops::i32_add(l676, 16i32))?;
            ops::i32_store(vm, 0, l676, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l676, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l676, 12u32, 1i32)?;
            l677 = l676;
            l678 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l679 = s_i32_0;
            ops::i32_store(vm, 0, l679, 0u32, ops::i32_add(l679, 16i32))?;
            ops::i32_store(vm, 0, l679, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l679, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l679, 12u32, 1i32)?;
            l680 = l679;
            l681 = 0i64;
            l682 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l683 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l683, 0u32, l681)?;
            ops::i64_store(vm, 0, l683, 8u32, l682)?;
            l684 = l683;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l685 = s_i32_0;
            ops::i32_store8(vm, 0, l685, 0u32, l665)?;
            ops::i32_store8(vm, 0, l685, 1u32, l666)?;
            ops::i32_store(vm, 0, l685, 4u32, l673)?;
            ops::i32_store(vm, 0, l685, 8u32, l675)?;
            ops::i32_store(vm, 0, l685, 12u32, l677)?;
            ops::i32_store8(vm, 0, l685, 16u32, l678)?;
            ops::i32_store(vm, 0, l685, 20u32, l680)?;
            ops::i32_store(vm, 0, l685, 24u32, l684)?;
            l686 = l685;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l687 = s_i32_0;
            ops::i32_store(vm, 0, l687, 0u32, l350)?;
            ops::i32_store(vm, 0, l687, 4u32, l372)?;
            ops::i32_store(vm, 0, l687, 8u32, l500)?;
            ops::i32_store(vm, 0, l687, 12u32, l570)?;
            ops::i32_store(vm, 0, l687, 16u32, l579)?;
            ops::i32_store(vm, 0, l687, 20u32, l642)?;
            ops::i32_store(vm, 0, l687, 24u32, l664)?;
            ops::i32_store(vm, 0, l687, 28u32, l686)?;
            l688 = l687;
            s_i32_0 = ops::i32_load8_u(vm, 0, l348, 8u32)?;
            l689 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l690 = s_i32_0;
            ops::i32_store8(vm, 0, l690, 0u32, l349)?;
            ops::i32_store(vm, 0, l690, 4u32, l688)?;
            ops::i32_store8(vm, 0, l690, 8u32, l689)?;
            l691 = l690;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l691);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l348, 4u32)?;
    l692 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l692, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_3: {
        if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l693 = 0i32;
            l694 = 0i32;
            l695 = 0i32;
            l696 = 0i32;
            l697 = 0i32;
            l698 = 0i64;
            l699 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l700 = s_i32_0;
            ops::i64_store(vm, 0, l700, 0u32, l698)?;
            ops::i64_store(vm, 0, l700, 8u32, l699)?;
            l701 = l700;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l702 = s_i32_0;
            ops::i32_store8(vm, 0, l702, 0u32, l697)?;
            ops::i32_store(vm, 0, l702, 4u32, l701)?;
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l706, 0u32, ops::i32_add(l706, 16i32))?;
            ops::i32_store(vm, 0, l706, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l706, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l706, 12u32, 1i32)?;
            l707 = l706;
            l708 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l709 = s_i32_0;
            ops::i32_store(vm, 0, l709, 0u32, ops::i32_add(l709, 16i32))?;
            ops::i32_store(vm, 0, l709, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l709, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l709, 12u32, 1i32)?;
            l710 = l709;
            l711 = 0i64;
            l712 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l713 = s_i32_0;
            ops::i64_store(vm, 0, l713, 0u32, l711)?;
            ops::i64_store(vm, 0, l713, 8u32, l712)?;
            l714 = l713;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l715 = s_i32_0;
            ops::i32_store8(vm, 0, l715, 0u32, l695)?;
            ops::i32_store8(vm, 0, l715, 1u32, l696)?;
            ops::i32_store(vm, 0, l715, 4u32, l703)?;
            ops::i32_store(vm, 0, l715, 8u32, l705)?;
            ops::i32_store(vm, 0, l715, 12u32, l707)?;
            ops::i32_store8(vm, 0, l715, 16u32, l708)?;
            ops::i32_store(vm, 0, l715, 20u32, l710)?;
            ops::i32_store(vm, 0, l715, 24u32, l714)?;
            l716 = l715;
            l717 = 0i32;
            l718 = 0i32;
            l719 = 0i32;
            l720 = 0i64;
            l721 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l722 = s_i32_0;
            ops::i64_store(vm, 0, l722, 0u32, l720)?;
            ops::i64_store(vm, 0, l722, 8u32, l721)?;
            l723 = l722;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l724 = s_i32_0;
            ops::i32_store8(vm, 0, l724, 0u32, l719)?;
            ops::i32_store(vm, 0, l724, 4u32, l723)?;
            l725 = l724;
            l726 = 0i32;
            l727 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l728 = s_i32_0;
            ops::i32_store(vm, 0, l728, 0u32, ops::i32_add(l728, 16i32))?;
            ops::i32_store(vm, 0, l728, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l728, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l728, 12u32, 1i32)?;
            l729 = l728;
            l730 = 0i64;
            l731 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l732 = s_i32_0;
            ops::i64_store(vm, 0, l732, 0u32, l730)?;
            ops::i64_store(vm, 0, l732, 8u32, l731)?;
            l733 = l732;
            l734 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l735 = s_i32_0;
            ops::i32_store(vm, 0, l735, 0u32, ops::i32_add(l735, 16i32))?;
            ops::i32_store(vm, 0, l735, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l735, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l735, 12u32, 1i32)?;
            l736 = l735;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l737 = s_i32_0;
            ops::i32_store8(vm, 0, l737, 0u32, l734)?;
            ops::i32_store(vm, 0, l737, 4u32, l736)?;
            l738 = l737;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l739 = s_i32_0;
            ops::i32_store(vm, 0, l739, 0u32, ops::i32_add(l739, 16i32))?;
            ops::i32_store(vm, 0, l739, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l739, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l739, 12u32, 1i32)?;
            l740 = l739;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l741 = s_i32_0;
            ops::i32_store(vm, 0, l741, 0u32, l738)?;
            ops::i32_store(vm, 0, l741, 4u32, l740)?;
            l742 = l741;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l743 = s_i32_0;
            ops::i32_store(vm, 0, l743, 0u32, l727)?;
            ops::i32_store(vm, 0, l743, 4u32, l729)?;
            ops::i32_store(vm, 0, l743, 8u32, l733)?;
            ops::i32_store(vm, 0, l743, 12u32, l742)?;
            l744 = l743;
            l745 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l746 = s_i32_0;
            ops::i32_store(vm, 0, l746, 0u32, ops::i32_add(l746, 16i32))?;
            ops::i32_store(vm, 0, l746, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l746, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l746, 12u32, 1i32)?;
            l747 = l746;
            l748 = 0i64;
            l749 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l750 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l750, 0u32, l748)?;
            ops::i64_store(vm, 0, l750, 8u32, l749)?;
            l751 = l750;
            l752 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l753 = s_i32_0;
            ops::i32_store(vm, 0, l753, 0u32, ops::i32_add(l753, 16i32))?;
            ops::i32_store(vm, 0, l753, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l753, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l753, 12u32, 1i32)?;
            l754 = l753;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l755 = s_i32_0;
            ops::i32_store8(vm, 0, l755, 0u32, l752)?;
            ops::i32_store(vm, 0, l755, 4u32, l754)?;
            l756 = l755;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l757 = s_i32_0;
            ops::i32_store(vm, 0, l757, 0u32, ops::i32_add(l757, 16i32))?;
            ops::i32_store(vm, 0, l757, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l757, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l757, 12u32, 1i32)?;
            l758 = l757;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l759 = s_i32_0;
            ops::i32_store(vm, 0, l759, 0u32, l756)?;
            ops::i32_store(vm, 0, l759, 4u32, l758)?;
            l760 = l759;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l761 = s_i32_0;
            ops::i32_store(vm, 0, l761, 0u32, l745)?;
            ops::i32_store(vm, 0, l761, 4u32, l747)?;
            ops::i32_store(vm, 0, l761, 8u32, l751)?;
            ops::i32_store(vm, 0, l761, 12u32, l760)?;
            l762 = l761;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l763 = s_i32_0;
            ops::i32_store(vm, 0, l763, 0u32, l726)?;
            ops::i32_store(vm, 0, l763, 4u32, l744)?;
            ops::i32_store(vm, 0, l763, 8u32, l762)?;
            l764 = l763;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l765 = s_i32_0;
            ops::i32_store(vm, 0, l765, 0u32, ops::i32_add(l765, 16i32))?;
            ops::i32_store(vm, 0, l765, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l765, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l765, 12u32, 1i32)?;
            l766 = l765;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l767 = s_i32_0;
            ops::i32_store(vm, 0, l767, 0u32, l764)?;
            ops::i32_store(vm, 0, l767, 4u32, l766)?;
            l768 = l767;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l769 = s_i32_0;
            ops::i32_store(vm, 0, l769, 0u32, ops::i32_add(l769, 16i32))?;
            ops::i32_store(vm, 0, l769, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l769, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l769, 12u32, 1i32)?;
            l770 = l769;
            l771 = 0i32;
            l772 = 0i32;
            l773 = 0i32;
            l774 = 0i32;
            l775 = 0i32;
            l776 = 0i32;
            l777 = 0i64;
            l778 = 0i64;
            l779 = 0i64;
            l780 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l781 = s_i32_0;
            ops::i64_store(vm, 0, l781, 0u32, l779)?;
            ops::i64_store(vm, 0, l781, 8u32, l780)?;
            l782 = l781;
            l783 = 0i64;
            l784 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l785 = s_i32_0;
            ops::i64_store(vm, 0, l785, 0u32, l783)?;
            ops::i64_store(vm, 0, l785, 8u32, l784)?;
            l786 = l785;
            l787 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l788 = s_i32_0;
            ops::i32_store(vm, 0, l788, 0u32, ops::i32_add(l788, 16i32))?;
            ops::i32_store(vm, 0, l788, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l788, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l788, 12u32, 1i32)?;
            l789 = l788;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l790 = s_i32_0;
            ops::i32_store8(vm, 0, l790, 0u32, l787)?;
            ops::i32_store(vm, 0, l790, 4u32, l789)?;
            l791 = l790;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l792 = s_i32_0;
            ops::i32_store(vm, 0, l792, 0u32, l773)?;
            ops::i32_store8(vm, 0, l792, 4u32, l774)?;
            ops::i32_store(vm, 0, l792, 8u32, l775)?;
            ops::i32_store(vm, 0, l792, 12u32, l776)?;
            ops::i64_store(vm, 0, l792, 16u32, l777)?;
            ops::i64_store(vm, 0, l792, 24u32, l778)?;
            ops::i32_store(vm, 0, l792, 32u32, l782)?;
            ops::i32_store(vm, 0, l792, 36u32, l786)?;
            ops::i32_store(vm, 0, l792, 40u32, l791)?;
            vm.deduct_1(host)?;
            l793 = l792;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l794 = s_i32_0;
            ops::i32_store(vm, 0, l794, 0u32, ops::i32_add(l794, 16i32))?;
            ops::i32_store(vm, 0, l794, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l794, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l794, 12u32, 1i32)?;
            l795 = l794;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l796 = s_i32_0;
            ops::i32_store(vm, 0, l796, 0u32, ops::i32_add(l796, 16i32))?;
            ops::i32_store(vm, 0, l796, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l796, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l796, 12u32, 1i32)?;
            l797 = l796;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l798 = s_i32_0;
            ops::i32_store(vm, 0, l798, 0u32, ops::i32_add(l798, 16i32))?;
            ops::i32_store(vm, 0, l798, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l798, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l798, 12u32, 1i32)?;
            l799 = l798;
            l800 = 0i32;
            l801 = 0i64;
            l802 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l803 = s_i32_0;
            ops::i64_store(vm, 0, l803, 0u32, l801)?;
            ops::i64_store(vm, 0, l803, 8u32, l802)?;
            l804 = l803;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l805 = s_i32_0;
            ops::i32_store8(vm, 0, l805, 0u32, l800)?;
            ops::i32_store(vm, 0, l805, 4u32, l804)?;
            l806 = l805;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l807 = s_i32_0;
            ops::i32_store(vm, 0, l807, 0u32, ops::i32_add(l807, 16i32))?;
            ops::i32_store(vm, 0, l807, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l807, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l807, 12u32, 1i32)?;
            l808 = l807;
            l809 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l810 = s_i32_0;
            ops::i32_store(vm, 0, l810, 0u32, ops::i32_add(l810, 16i32))?;
            ops::i32_store(vm, 0, l810, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l810, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l810, 12u32, 1i32)?;
            l811 = l810;
            l812 = 0i64;
            l813 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l814 = s_i32_0;
            ops::i64_store(vm, 0, l814, 0u32, l812)?;
            ops::i64_store(vm, 0, l814, 8u32, l813)?;
            l815 = l814;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l816 = s_i32_0;
            ops::i32_store(vm, 0, l816, 0u32, l809)?;
            ops::i32_store(vm, 0, l816, 4u32, l811)?;
            ops::i32_store(vm, 0, l816, 8u32, l815)?;
            l817 = l816;
            l818 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l819 = s_i32_0;
            ops::i32_store(vm, 0, l819, 0u32, ops::i32_add(l819, 16i32))?;
            ops::i32_store(vm, 0, l819, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l819, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l819, 12u32, 1i32)?;
            l820 = l819;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l821 = s_i32_0;
            ops::i32_store(vm, 0, l821, 0u32, ops::i32_add(l821, 16i32))?;
            ops::i32_store(vm, 0, l821, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l821, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l821, 12u32, 1i32)?;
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
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l829, 0u32, ops::i32_add(l829, 16i32))?;
            ops::i32_store(vm, 0, l829, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l829, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l829, 12u32, 1i32)?;
            l830 = l829;
            l831 = 0i64;
            l832 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l833 = s_i32_0;
            ops::i64_store(vm, 0, l833, 0u32, l831)?;
            ops::i64_store(vm, 0, l833, 8u32, l832)?;
            l834 = l833;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 64i32, host)?;
            l835 = s_i32_0;
            ops::i32_store8(vm, 0, l835, 0u32, l771)?;
            ops::i32_store8(vm, 0, l835, 1u32, l772)?;
            ops::i32_store(vm, 0, l835, 4u32, l793)?;
            ops::i32_store(vm, 0, l835, 8u32, l795)?;
            ops::i32_store(vm, 0, l835, 12u32, l797)?;
            ops::i32_store(vm, 0, l835, 16u32, l799)?;
            ops::i32_store(vm, 0, l835, 20u32, l806)?;
            ops::i32_store(vm, 0, l835, 24u32, l808)?;
            ops::i32_store(vm, 0, l835, 28u32, l817)?;
            ops::i32_store(vm, 0, l835, 32u32, l818)?;
            ops::i32_store(vm, 0, l835, 36u32, l820)?;
            ops::i32_store(vm, 0, l835, 40u32, l822)?;
            ops::i32_store(vm, 0, l835, 44u32, l824)?;
            ops::i32_store(vm, 0, l835, 48u32, l826)?;
            ops::i32_store(vm, 0, l835, 52u32, l828)?;
            ops::i32_store(vm, 0, l835, 56u32, l830)?;
            ops::i32_store(vm, 0, l835, 60u32, l834)?;
            l836 = l835;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l837 = s_i32_0;
            ops::i32_store(vm, 0, l837, 0u32, ops::i32_add(l837, 16i32))?;
            ops::i32_store(vm, 0, l837, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l837, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l837, 12u32, 1i32)?;
            l838 = l837;
            l839 = 0i64;
            l840 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l841 = s_i32_0;
            ops::i64_store(vm, 0, l841, 0u32, l839)?;
            ops::i64_store(vm, 0, l841, 8u32, l840)?;
            l842 = l841;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l843 = s_i32_0;
            ops::i32_store8(vm, 0, l843, 0u32, l717)?;
            ops::i32_store8(vm, 0, l843, 1u32, l718)?;
            ops::i32_store(vm, 0, l843, 4u32, l725)?;
            ops::i32_store(vm, 0, l843, 8u32, l768)?;
            ops::i32_store(vm, 0, l843, 12u32, l770)?;
            ops::i32_store(vm, 0, l843, 16u32, l836)?;
            ops::i32_store(vm, 0, l843, 20u32, l838)?;
            ops::i32_store(vm, 0, l843, 24u32, l842)?;
            l844 = l843;
            l845 = 0i32;
            l846 = 0i32;
            l847 = 0i32;
            l848 = 0i64;
            l849 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l850 = s_i32_0;
            ops::i64_store(vm, 0, l850, 0u32, l848)?;
            ops::i64_store(vm, 0, l850, 8u32, l849)?;
            l851 = l850;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l852 = s_i32_0;
            ops::i32_store8(vm, 0, l852, 0u32, l847)?;
            ops::i32_store(vm, 0, l852, 4u32, l851)?;
            l853 = l852;
            l854 = 0i32;
            l855 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l856 = s_i32_0;
            ops::i32_store(vm, 0, l856, 0u32, ops::i32_add(l856, 16i32))?;
            ops::i32_store(vm, 0, l856, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l856, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l856, 12u32, 1i32)?;
            l857 = l856;
            l858 = 0i64;
            l859 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l860 = s_i32_0;
            ops::i64_store(vm, 0, l860, 0u32, l858)?;
            ops::i64_store(vm, 0, l860, 8u32, l859)?;
            l861 = l860;
            l862 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l863 = s_i32_0;
            ops::i32_store(vm, 0, l863, 0u32, ops::i32_add(l863, 16i32))?;
            ops::i32_store(vm, 0, l863, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l863, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l863, 12u32, 1i32)?;
            l864 = l863;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l865 = s_i32_0;
            ops::i32_store8(vm, 0, l865, 0u32, l862)?;
            ops::i32_store(vm, 0, l865, 4u32, l864)?;
            l866 = l865;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l867 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l867, 0u32, ops::i32_add(l867, 16i32))?;
            ops::i32_store(vm, 0, l867, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l867, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l867, 12u32, 1i32)?;
            l868 = l867;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l869 = s_i32_0;
            ops::i32_store(vm, 0, l869, 0u32, l866)?;
            ops::i32_store(vm, 0, l869, 4u32, l868)?;
            l870 = l869;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l871 = s_i32_0;
            ops::i32_store(vm, 0, l871, 0u32, l855)?;
            ops::i32_store(vm, 0, l871, 4u32, l857)?;
            ops::i32_store(vm, 0, l871, 8u32, l861)?;
            ops::i32_store(vm, 0, l871, 12u32, l870)?;
            l872 = l871;
            l873 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l874 = s_i32_0;
            ops::i32_store(vm, 0, l874, 0u32, ops::i32_add(l874, 16i32))?;
            ops::i32_store(vm, 0, l874, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l874, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l874, 12u32, 1i32)?;
            l875 = l874;
            l876 = 0i64;
            l877 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l878 = s_i32_0;
            ops::i64_store(vm, 0, l878, 0u32, l876)?;
            ops::i64_store(vm, 0, l878, 8u32, l877)?;
            l879 = l878;
            l880 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l881 = s_i32_0;
            ops::i32_store(vm, 0, l881, 0u32, ops::i32_add(l881, 16i32))?;
            ops::i32_store(vm, 0, l881, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l881, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l881, 12u32, 1i32)?;
            l882 = l881;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l883 = s_i32_0;
            ops::i32_store8(vm, 0, l883, 0u32, l880)?;
            ops::i32_store(vm, 0, l883, 4u32, l882)?;
            l884 = l883;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l885 = s_i32_0;
            ops::i32_store(vm, 0, l885, 0u32, ops::i32_add(l885, 16i32))?;
            ops::i32_store(vm, 0, l885, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l885, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l885, 12u32, 1i32)?;
            l886 = l885;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l887 = s_i32_0;
            ops::i32_store(vm, 0, l887, 0u32, l884)?;
            ops::i32_store(vm, 0, l887, 4u32, l886)?;
            l888 = l887;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l889 = s_i32_0;
            ops::i32_store(vm, 0, l889, 0u32, l873)?;
            ops::i32_store(vm, 0, l889, 4u32, l875)?;
            ops::i32_store(vm, 0, l889, 8u32, l879)?;
            ops::i32_store(vm, 0, l889, 12u32, l888)?;
            l890 = l889;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l891 = s_i32_0;
            ops::i32_store(vm, 0, l891, 0u32, l854)?;
            ops::i32_store(vm, 0, l891, 4u32, l872)?;
            ops::i32_store(vm, 0, l891, 8u32, l890)?;
            l892 = l891;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l893 = s_i32_0;
            ops::i32_store(vm, 0, l893, 0u32, ops::i32_add(l893, 16i32))?;
            ops::i32_store(vm, 0, l893, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l893, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l893, 12u32, 1i32)?;
            l894 = l893;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l895 = s_i32_0;
            ops::i32_store(vm, 0, l895, 0u32, l892)?;
            ops::i32_store(vm, 0, l895, 4u32, l894)?;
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
            l901 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l902 = s_i32_0;
            ops::i32_store(vm, 0, l902, 0u32, ops::i32_add(l902, 16i32))?;
            ops::i32_store(vm, 0, l902, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l902, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l902, 12u32, 1i32)?;
            l903 = l902;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l904 = s_i32_0;
            ops::i32_store(vm, 0, l904, 0u32, ops::i32_add(l904, 16i32))?;
            ops::i32_store(vm, 0, l904, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l904, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l904, 12u32, 1i32)?;
            l905 = l904;
            l906 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l907 = s_i32_0;
            ops::i32_store(vm, 0, l907, 0u32, ops::i32_add(l907, 16i32))?;
            ops::i32_store(vm, 0, l907, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l907, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l907, 12u32, 1i32)?;
            l908 = l907;
            l909 = 0i64;
            l910 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l911 = s_i32_0;
            ops::i64_store(vm, 0, l911, 0u32, l909)?;
            ops::i64_store(vm, 0, l911, 8u32, l910)?;
            l912 = l911;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
            l913 = s_i32_0;
            ops::i32_store8(vm, 0, l913, 0u32, l845)?;
            ops::i32_store8(vm, 0, l913, 1u32, l846)?;
            ops::i32_store(vm, 0, l913, 4u32, l853)?;
            ops::i32_store(vm, 0, l913, 8u32, l896)?;
            ops::i32_store(vm, 0, l913, 12u32, l898)?;
            ops::i32_store(vm, 0, l913, 16u32, l900)?;
            ops::i32_store8(vm, 0, l913, 20u32, l901)?;
            ops::i32_store(vm, 0, l913, 24u32, l903)?;
            ops::i32_store(vm, 0, l913, 28u32, l905)?;
            ops::i32_store8(vm, 0, l913, 32u32, l906)?;
            ops::i32_store(vm, 0, l913, 36u32, l908)?;
            ops::i32_store(vm, 0, l913, 40u32, l912)?;
            l914 = l913;
            l915 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l916 = s_i32_0;
            ops::i32_store(vm, 0, l916, 0u32, ops::i32_add(l916, 16i32))?;
            ops::i32_store(vm, 0, l916, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l916, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l916, 12u32, 1i32)?;
            l917 = l916;
            l918 = 0i64;
            l919 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l920 = s_i32_0;
            ops::i64_store(vm, 0, l920, 0u32, l918)?;
            ops::i64_store(vm, 0, l920, 8u32, l919)?;
            l921 = l920;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l922 = s_i32_0;
            ops::i32_store8(vm, 0, l922, 0u32, l915)?;
            ops::i32_store(vm, 0, l922, 4u32, l917)?;
            ops::i32_store(vm, 0, l922, 8u32, l921)?;
            l923 = l922;
            l924 = 0i32;
            l925 = 0i32;
            l926 = 0i32;
            l927 = 0i32;
            l928 = 0i64;
            l929 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l930 = s_i32_0;
            ops::i64_store(vm, 0, l930, 0u32, l928)?;
            ops::i64_store(vm, 0, l930, 8u32, l929)?;
            l931 = l930;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l932 = s_i32_0;
            ops::i32_store8(vm, 0, l932, 0u32, l927)?;
            ops::i32_store(vm, 0, l932, 4u32, l931)?;
            l933 = l932;
            l934 = 0i32;
            l935 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l936 = s_i32_0;
            ops::i32_store(vm, 0, l936, 0u32, ops::i32_add(l936, 16i32))?;
            ops::i32_store(vm, 0, l936, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l936, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l936, 12u32, 1i32)?;
            l937 = l936;
            l938 = 0i64;
            l939 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l940 = s_i32_0;
            ops::i64_store(vm, 0, l940, 0u32, l938)?;
            ops::i64_store(vm, 0, l940, 8u32, l939)?;
            l941 = l940;
            l942 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l943 = s_i32_0;
            ops::i32_store(vm, 0, l943, 0u32, ops::i32_add(l943, 16i32))?;
            ops::i32_store(vm, 0, l943, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l943, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l943, 12u32, 1i32)?;
            l944 = l943;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l945 = s_i32_0;
            ops::i32_store8(vm, 0, l945, 0u32, l942)?;
            ops::i32_store(vm, 0, l945, 4u32, l944)?;
            l946 = l945;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l947 = s_i32_0;
            ops::i32_store(vm, 0, l947, 0u32, ops::i32_add(l947, 16i32))?;
            ops::i32_store(vm, 0, l947, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l947, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l947, 12u32, 1i32)?;
            l948 = l947;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l949 = s_i32_0;
            ops::i32_store(vm, 0, l949, 0u32, l946)?;
            ops::i32_store(vm, 0, l949, 4u32, l948)?;
            l950 = l949;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l951 = s_i32_0;
            ops::i32_store(vm, 0, l951, 0u32, l935)?;
            ops::i32_store(vm, 0, l951, 4u32, l937)?;
            ops::i32_store(vm, 0, l951, 8u32, l941)?;
            ops::i32_store(vm, 0, l951, 12u32, l950)?;
            l952 = l951;
            l953 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l954 = s_i32_0;
            ops::i32_store(vm, 0, l954, 0u32, ops::i32_add(l954, 16i32))?;
            ops::i32_store(vm, 0, l954, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l954, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l954, 12u32, 1i32)?;
            l955 = l954;
            l956 = 0i64;
            l957 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l958 = s_i32_0;
            ops::i64_store(vm, 0, l958, 0u32, l956)?;
            ops::i64_store(vm, 0, l958, 8u32, l957)?;
            l959 = l958;
            l960 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l961 = s_i32_0;
            ops::i32_store(vm, 0, l961, 0u32, ops::i32_add(l961, 16i32))?;
            ops::i32_store(vm, 0, l961, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l961, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l961, 12u32, 1i32)?;
            l962 = l961;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l963 = s_i32_0;
            ops::i32_store8(vm, 0, l963, 0u32, l960)?;
            ops::i32_store(vm, 0, l963, 4u32, l962)?;
            l964 = l963;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l965 = s_i32_0;
            ops::i32_store(vm, 0, l965, 0u32, ops::i32_add(l965, 16i32))?;
            ops::i32_store(vm, 0, l965, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l965, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l965, 12u32, 1i32)?;
            l966 = l965;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l967 = s_i32_0;
            ops::i32_store(vm, 0, l967, 0u32, l964)?;
            ops::i32_store(vm, 0, l967, 4u32, l966)?;
            l968 = l967;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l969 = s_i32_0;
            ops::i32_store(vm, 0, l969, 0u32, l953)?;
            ops::i32_store(vm, 0, l969, 4u32, l955)?;
            ops::i32_store(vm, 0, l969, 8u32, l959)?;
            ops::i32_store(vm, 0, l969, 12u32, l968)?;
            l970 = l969;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l971 = s_i32_0;
            ops::i32_store(vm, 0, l971, 0u32, l934)?;
            ops::i32_store(vm, 0, l971, 4u32, l952)?;
            ops::i32_store(vm, 0, l971, 8u32, l970)?;
            l972 = l971;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l973 = s_i32_0;
            ops::i32_store(vm, 0, l973, 0u32, ops::i32_add(l973, 16i32))?;
            ops::i32_store(vm, 0, l973, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l973, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l973, 12u32, 1i32)?;
            l974 = l973;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l975 = s_i32_0;
            ops::i32_store(vm, 0, l975, 0u32, l972)?;
            ops::i32_store(vm, 0, l975, 4u32, l974)?;
            l976 = l975;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l977 = s_i32_0;
            ops::i32_store(vm, 0, l977, 0u32, ops::i32_add(l977, 16i32))?;
            ops::i32_store(vm, 0, l977, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l977, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l977, 12u32, 1i32)?;
            l978 = l977;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l979 = s_i32_0;
            ops::i32_store(vm, 0, l979, 0u32, ops::i32_add(l979, 16i32))?;
            ops::i32_store(vm, 0, l979, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l979, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l979, 12u32, 1i32)?;
            l980 = l979;
            l981 = 0i64;
            l982 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l983 = s_i32_0;
            ops::i64_store(vm, 0, l983, 0u32, l981)?;
            ops::i64_store(vm, 0, l983, 8u32, l982)?;
            vm.deduct_1(host)?;
            l984 = l983;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l985 = s_i32_0;
            ops::i32_store8(vm, 0, l985, 0u32, l924)?;
            ops::i32_store8(vm, 0, l985, 1u32, l925)?;
            ops::i32_store8(vm, 0, l985, 2u32, l926)?;
            ops::i32_store(vm, 0, l985, 4u32, l933)?;
            ops::i32_store(vm, 0, l985, 8u32, l976)?;
            ops::i32_store(vm, 0, l985, 12u32, l978)?;
            ops::i32_store(vm, 0, l985, 16u32, l980)?;
            ops::i32_store(vm, 0, l985, 20u32, l984)?;
            l986 = l985;
            l987 = 0i32;
            l988 = 0i32;
            l989 = 0i32;
            l990 = 0i64;
            l991 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l992 = s_i32_0;
            ops::i64_store(vm, 0, l992, 0u32, l990)?;
            ops::i64_store(vm, 0, l992, 8u32, l991)?;
            l993 = l992;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l994 = s_i32_0;
            ops::i32_store8(vm, 0, l994, 0u32, l989)?;
            ops::i32_store(vm, 0, l994, 4u32, l993)?;
            l995 = l994;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l996 = s_i32_0;
            ops::i32_store(vm, 0, l996, 0u32, ops::i32_add(l996, 16i32))?;
            ops::i32_store(vm, 0, l996, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l996, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l996, 12u32, 1i32)?;
            l997 = l996;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l998 = s_i32_0;
            ops::i32_store(vm, 0, l998, 0u32, ops::i32_add(l998, 16i32))?;
            ops::i32_store(vm, 0, l998, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l998, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l998, 12u32, 1i32)?;
            l999 = l998;
            l1000 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1001 = s_i32_0;
            ops::i32_store(vm, 0, l1001, 0u32, ops::i32_add(l1001, 16i32))?;
            ops::i32_store(vm, 0, l1001, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1001, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1001, 12u32, 1i32)?;
            l1002 = l1001;
            l1003 = 0i64;
            l1004 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1005 = s_i32_0;
            ops::i64_store(vm, 0, l1005, 0u32, l1003)?;
            ops::i64_store(vm, 0, l1005, 8u32, l1004)?;
            l1006 = l1005;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l1007 = s_i32_0;
            ops::i32_store8(vm, 0, l1007, 0u32, l987)?;
            ops::i32_store8(vm, 0, l1007, 1u32, l988)?;
            ops::i32_store(vm, 0, l1007, 4u32, l995)?;
            ops::i32_store(vm, 0, l1007, 8u32, l997)?;
            ops::i32_store(vm, 0, l1007, 12u32, l999)?;
            ops::i32_store8(vm, 0, l1007, 16u32, l1000)?;
            ops::i32_store(vm, 0, l1007, 20u32, l1002)?;
            ops::i32_store(vm, 0, l1007, 24u32, l1006)?;
            l1008 = l1007;
            l1009 = 0i32;
            l1010 = 0i32;
            l1011 = 0i32;
            l1012 = 0i64;
            l1013 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1014 = s_i32_0;
            ops::i64_store(vm, 0, l1014, 0u32, l1012)?;
            ops::i64_store(vm, 0, l1014, 8u32, l1013)?;
            l1015 = l1014;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l1016 = s_i32_0;
            ops::i32_store8(vm, 0, l1016, 0u32, l1011)?;
            ops::i32_store(vm, 0, l1016, 4u32, l1015)?;
            l1017 = l1016;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1018 = s_i32_0;
            ops::i32_store(vm, 0, l1018, 0u32, ops::i32_add(l1018, 16i32))?;
            ops::i32_store(vm, 0, l1018, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1018, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1018, 12u32, 1i32)?;
            l1019 = l1018;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1020 = s_i32_0;
            ops::i32_store(vm, 0, l1020, 0u32, ops::i32_add(l1020, 16i32))?;
            ops::i32_store(vm, 0, l1020, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1020, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1020, 12u32, 1i32)?;
            l1021 = l1020;
            l1022 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1023 = s_i32_0;
            ops::i32_store(vm, 0, l1023, 0u32, ops::i32_add(l1023, 16i32))?;
            ops::i32_store(vm, 0, l1023, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1023, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1023, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l1024 = l1023;
            l1025 = 0i64;
            l1026 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l1027 = s_i32_0;
            ops::i64_store(vm, 0, l1027, 0u32, l1025)?;
            ops::i64_store(vm, 0, l1027, 8u32, l1026)?;
            l1028 = l1027;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l1029 = s_i32_0;
            ops::i32_store8(vm, 0, l1029, 0u32, l1009)?;
            ops::i32_store8(vm, 0, l1029, 1u32, l1010)?;
            ops::i32_store(vm, 0, l1029, 4u32, l1017)?;
            ops::i32_store(vm, 0, l1029, 8u32, l1019)?;
            ops::i32_store(vm, 0, l1029, 12u32, l1021)?;
            ops::i32_store8(vm, 0, l1029, 16u32, l1022)?;
            ops::i32_store(vm, 0, l1029, 20u32, l1024)?;
            ops::i32_store(vm, 0, l1029, 24u32, l1028)?;
            l1030 = l1029;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l1031 = s_i32_0;
            ops::i32_store(vm, 0, l1031, 0u32, l694)?;
            ops::i32_store(vm, 0, l1031, 4u32, l716)?;
            ops::i32_store(vm, 0, l1031, 8u32, l844)?;
            ops::i32_store(vm, 0, l1031, 12u32, l914)?;
            ops::i32_store(vm, 0, l1031, 16u32, l923)?;
            ops::i32_store(vm, 0, l1031, 20u32, l986)?;
            ops::i32_store(vm, 0, l1031, 24u32, l1008)?;
            ops::i32_store(vm, 0, l1031, 28u32, l1030)?;
            l1032 = l1031;
            l1033 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l1034 = s_i32_0;
            ops::i32_store8(vm, 0, l1034, 0u32, l693)?;
            ops::i32_store(vm, 0, l1034, 4u32, l1032)?;
            ops::i32_store8(vm, 0, l1034, 8u32, l1033)?;
            l1035 = l1034;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l1035);
        } else {
        }
    }
    l1036 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l692, 0u32)?;
    l1037 = s_i32_0;
    l1038 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l1039 = s_i32_0;
    ops::i32_store8(vm, 0, l1039, 0u32, l1036)?;
    ops::i32_store(vm, 0, l1039, 4u32, l1037)?;
    ops::i32_store8(vm, 0, l1039, 8u32, l1038)?;
    l1040 = l1039;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l1040);
    }

    #[inline(never)]
    pub fn f_1f0f006c6524(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l45: i32 = 0i32;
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
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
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
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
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
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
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
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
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
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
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
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l17)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l6)?;
            ops::i32_store(vm, 0, l22, 4u32, l8)?;
            ops::i32_store(vm, 0, l22, 8u32, l12)?;
            ops::i32_store(vm, 0, l22, 12u32, l21)?;
            l23 = l22;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            l27 = 0i64;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l35)?;
            ops::i32_store(vm, 0, l38, 4u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l24)?;
            ops::i32_store(vm, 0, l40, 4u32, l26)?;
            ops::i32_store(vm, 0, l40, 8u32, l30)?;
            ops::i32_store(vm, 0, l40, 12u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l5)?;
            ops::i32_store(vm, 0, l42, 4u32, l23)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l43)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            l53 = 0i64;
            l54 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l47)?;
            ops::i32_store(vm, 0, l57, 4u32, l49)?;
            ops::i32_store8(vm, 0, l57, 8u32, l50)?;
            ops::i32_store(vm, 0, l57, 12u32, l52)?;
            ops::i32_store(vm, 0, l57, 16u32, l56)?;
            l58 = l57;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l60 = s_i32_0;
            ops::i32_store8(vm, 0, l60, 0u32, l4)?;
            ops::i32_store(vm, 0, l60, 4u32, l58)?;
            ops::i32_store8(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l61);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l62 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l62, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l1, host)?;
    l63 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l64 = 0i32;
            l65 = 0i32;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            l69 = 0i64;
            l70 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i64_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            l73 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l76 = s_i32_0;
            ops::i32_store8(vm, 0, l76, 0u32, l73)?;
            ops::i32_store(vm, 0, l76, 4u32, l75)?;
            l77 = l76;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l78 = s_i32_0;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            l79 = l78;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, l77)?;
            ops::i32_store(vm, 0, l80, 4u32, l79)?;
            l81 = l80;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l66)?;
            ops::i32_store(vm, 0, l82, 4u32, l68)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l82, 8u32, l72)?;
            ops::i32_store(vm, 0, l82, 12u32, l81)?;
            l83 = l82;
            l84 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            l87 = 0i64;
            l88 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i64_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l91)?;
            ops::i32_store(vm, 0, l94, 4u32, l93)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
            l97 = l96;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l98 = s_i32_0;
            ops::i32_store(vm, 0, l98, 0u32, l95)?;
            ops::i32_store(vm, 0, l98, 4u32, l97)?;
            l99 = l98;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l100 = s_i32_0;
            ops::i32_store(vm, 0, l100, 0u32, l84)?;
            ops::i32_store(vm, 0, l100, 4u32, l86)?;
            ops::i32_store(vm, 0, l100, 8u32, l90)?;
            ops::i32_store(vm, 0, l100, 12u32, l99)?;
            l101 = l100;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l102 = s_i32_0;
            ops::i32_store(vm, 0, l102, 0u32, l65)?;
            ops::i32_store(vm, 0, l102, 4u32, l83)?;
            ops::i32_store(vm, 0, l102, 8u32, l101)?;
            l103 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l104 = s_i32_0;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            l105 = l104;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l106 = s_i32_0;
            ops::i32_store(vm, 0, l106, 0u32, l103)?;
            ops::i32_store(vm, 0, l106, 4u32, l105)?;
            l107 = l106;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l108 = s_i32_0;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            l109 = l108;
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            l113 = 0i64;
            l114 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l115 = s_i32_0;
            ops::i64_store(vm, 0, l115, 0u32, l113)?;
            ops::i64_store(vm, 0, l115, 8u32, l114)?;
            l116 = l115;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, l107)?;
            ops::i32_store(vm, 0, l117, 4u32, l109)?;
            ops::i32_store8(vm, 0, l117, 8u32, l110)?;
            ops::i32_store(vm, 0, l117, 12u32, l112)?;
            ops::i32_store(vm, 0, l117, 16u32, l116)?;
            l118 = l117;
            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 8u32)?;
            l119 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l120 = s_i32_0;
            ops::i32_store8(vm, 0, l120, 0u32, l64)?;
            ops::i32_store(vm, 0, l120, 4u32, l118)?;
            ops::i32_store8(vm, 0, l120, 8u32, l119)?;
            vm.deduct_1(host)?;
            l121 = l120;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l121);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
    l122 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l122, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l1, host)?;
    l123 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l123, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l124 = 0i32;
            l125 = 0i32;
            l126 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
            l128 = l127;
            l129 = 0i64;
            l130 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l131 = s_i32_0;
            ops::i64_store(vm, 0, l131, 0u32, l129)?;
            ops::i64_store(vm, 0, l131, 8u32, l130)?;
            l132 = l131;
            l133 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
            ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
            l135 = l134;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l136 = s_i32_0;
            ops::i32_store8(vm, 0, l136, 0u32, l133)?;
            ops::i32_store(vm, 0, l136, 4u32, l135)?;
            l137 = l136;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l138 = s_i32_0;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            l139 = l138;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l140 = s_i32_0;
            ops::i32_store(vm, 0, l140, 0u32, l137)?;
            ops::i32_store(vm, 0, l140, 4u32, l139)?;
            vm.deduct_1(host)?;
            l141 = l140;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l142 = s_i32_0;
            ops::i32_store(vm, 0, l142, 0u32, l126)?;
            ops::i32_store(vm, 0, l142, 4u32, l128)?;
            ops::i32_store(vm, 0, l142, 8u32, l132)?;
            ops::i32_store(vm, 0, l142, 12u32, l141)?;
            l143 = l142;
            l144 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
            l146 = l145;
            l147 = 0i64;
            l148 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l149 = s_i32_0;
            ops::i64_store(vm, 0, l149, 0u32, l147)?;
            ops::i64_store(vm, 0, l149, 8u32, l148)?;
            l150 = l149;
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
            l155 = l154;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l156 = s_i32_0;
            ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
            ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
            l157 = l156;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l158 = s_i32_0;
            ops::i32_store(vm, 0, l158, 0u32, l155)?;
            ops::i32_store(vm, 0, l158, 4u32, l157)?;
            l159 = l158;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l160 = s_i32_0;
            ops::i32_store(vm, 0, l160, 0u32, l144)?;
            ops::i32_store(vm, 0, l160, 4u32, l146)?;
            ops::i32_store(vm, 0, l160, 8u32, l150)?;
            ops::i32_store(vm, 0, l160, 12u32, l159)?;
            l161 = l160;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l162 = s_i32_0;
            ops::i32_store(vm, 0, l162, 0u32, l125)?;
            ops::i32_store(vm, 0, l162, 4u32, l143)?;
            ops::i32_store(vm, 0, l162, 8u32, l161)?;
            l163 = l162;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l166 = s_i32_0;
            ops::i32_store(vm, 0, l166, 0u32, l163)?;
            ops::i32_store(vm, 0, l166, 4u32, l165)?;
            l167 = l166;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
            ops::i32_store(vm, 0, l168, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
            l169 = l168;
            l170 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l171 = s_i32_0;
            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
            l172 = l171;
            l173 = 0i64;
            l174 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l175 = s_i32_0;
            ops::i64_store(vm, 0, l175, 0u32, l173)?;
            ops::i64_store(vm, 0, l175, 8u32, l174)?;
            l176 = l175;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l177 = s_i32_0;
            ops::i32_store(vm, 0, l177, 0u32, l167)?;
            ops::i32_store(vm, 0, l177, 4u32, l169)?;
            ops::i32_store8(vm, 0, l177, 8u32, l170)?;
            ops::i32_store(vm, 0, l177, 12u32, l172)?;
            ops::i32_store(vm, 0, l177, 16u32, l176)?;
            l178 = l177;
            s_i32_0 = ops::i32_load8_u(vm, 0, l123, 8u32)?;
            l179 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l180 = s_i32_0;
            ops::i32_store8(vm, 0, l180, 0u32, l124)?;
            ops::i32_store(vm, 0, l180, 4u32, l178)?;
            ops::i32_store8(vm, 0, l180, 8u32, l179)?;
            l181 = l180;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l181);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l123, 4u32)?;
    l182 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l182, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l183 = 0i32;
            l184 = 0i32;
            l185 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l186 = s_i32_0;
            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
            ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
            l187 = l186;
            l188 = 0i64;
            l189 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l190 = s_i32_0;
            ops::i64_store(vm, 0, l190, 0u32, l188)?;
            ops::i64_store(vm, 0, l190, 8u32, l189)?;
            l191 = l190;
            l192 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l193 = s_i32_0;
            ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
            ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
            l194 = l193;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l195 = s_i32_0;
            ops::i32_store8(vm, 0, l195, 0u32, l192)?;
            ops::i32_store(vm, 0, l195, 4u32, l194)?;
            l196 = l195;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l198 = l197;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, l196)?;
            ops::i32_store(vm, 0, l199, 4u32, l198)?;
            l200 = l199;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l201 = s_i32_0;
            ops::i32_store(vm, 0, l201, 0u32, l185)?;
            ops::i32_store(vm, 0, l201, 4u32, l187)?;
            ops::i32_store(vm, 0, l201, 8u32, l191)?;
            ops::i32_store(vm, 0, l201, 12u32, l200)?;
            l202 = l201;
            l203 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l204 = s_i32_0;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            l205 = l204;
            l206 = 0i64;
            l207 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l208 = s_i32_0;
            ops::i64_store(vm, 0, l208, 0u32, l206)?;
            ops::i64_store(vm, 0, l208, 8u32, l207)?;
            l209 = l208;
            l210 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
            ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
            l212 = l211;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l213 = s_i32_0;
            ops::i32_store8(vm, 0, l213, 0u32, l210)?;
            ops::i32_store(vm, 0, l213, 4u32, l212)?;
            l214 = l213;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l215 = s_i32_0;
            ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
            ops::i32_store(vm, 0, l215, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l215, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
            l216 = l215;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l217 = s_i32_0;
            ops::i32_store(vm, 0, l217, 0u32, l214)?;
            ops::i32_store(vm, 0, l217, 4u32, l216)?;
            l218 = l217;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l219 = s_i32_0;
            ops::i32_store(vm, 0, l219, 0u32, l203)?;
            ops::i32_store(vm, 0, l219, 4u32, l205)?;
            ops::i32_store(vm, 0, l219, 8u32, l209)?;
            ops::i32_store(vm, 0, l219, 12u32, l218)?;
            l220 = l219;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, l184)?;
            ops::i32_store(vm, 0, l221, 4u32, l202)?;
            ops::i32_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l223 = s_i32_0;
            ops::i32_store(vm, 0, l223, 0u32, ops::i32_add(l223, 16i32))?;
            ops::i32_store(vm, 0, l223, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l223, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l223, 12u32, 1i32)?;
            l224 = l223;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l225 = s_i32_0;
            ops::i32_store(vm, 0, l225, 0u32, l222)?;
            ops::i32_store(vm, 0, l225, 4u32, l224)?;
            l226 = l225;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l227 = s_i32_0;
            ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
            ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
            l228 = l227;
            l229 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l230 = s_i32_0;
            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
            ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
            l231 = l230;
            l232 = 0i64;
            l233 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l234 = s_i32_0;
            ops::i64_store(vm, 0, l234, 0u32, l232)?;
            ops::i64_store(vm, 0, l234, 8u32, l233)?;
            l235 = l234;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l236 = s_i32_0;
            ops::i32_store(vm, 0, l236, 0u32, l226)?;
            ops::i32_store(vm, 0, l236, 4u32, l228)?;
            ops::i32_store8(vm, 0, l236, 8u32, l229)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l236, 12u32, l231)?;
            ops::i32_store(vm, 0, l236, 16u32, l235)?;
            l237 = l236;
            l238 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l239 = s_i32_0;
            ops::i32_store8(vm, 0, l239, 0u32, l183)?;
            ops::i32_store(vm, 0, l239, 4u32, l237)?;
            ops::i32_store8(vm, 0, l239, 8u32, l238)?;
            l240 = l239;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l240);
        } else {
        }
    }
    l241 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
    l242 = s_i32_0;
    l243 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l244 = s_i32_0;
    ops::i32_store8(vm, 0, l244, 0u32, l241)?;
    ops::i32_store(vm, 0, l244, 4u32, l242)?;
    ops::i32_store8(vm, 0, l244, 8u32, l243)?;
    l245 = l244;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l245);
    }

    #[inline(never)]
    pub fn f_e82bfb618548(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, l1, host)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 8u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l10 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, l1, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store8(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l18 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l18, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, s_i64_1, l1, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 8u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l20)?;
            ops::i32_store(vm, 0, l24, 4u32, l22)?;
            ops::i32_store8(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l26 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l26, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_ne(s_i64_0, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            l30 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l27)?;
            ops::i32_store(vm, 0, l31, 4u32, l29)?;
            ops::i32_store8(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l32);
        } else {
        }
    }
    l33 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l34 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    l37 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l38 = s_i32_0;
    ops::i32_store8(vm, 0, l38, 0u32, l33)?;
    ops::i32_store(vm, 0, l38, 4u32, l36)?;
    ops::i32_store8(vm, 0, l38, 8u32, l37)?;
    vm.deduct_1(host)?;
    l39 = l38;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_ea3beba456d7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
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
    let mut l111: i64 = 0i64;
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
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l4 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l8 = s_i32_0;
    l9 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l9, l8) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l7, ops::i32_mul(l9, 4i32)), 0u32)?;
            l10 = s_i32_0;
            'blk_5: {
                vm.enter_call()?;
                let __call_res = Self::f_ea3beba456d7(vm, dispatch, g_map, c_map, l10, l1, host);
                vm.exit_call();
                s_i32_1 = __call_res?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, s_i32_1, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 40u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_6;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_8: {
                l17 = l16;
                s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_ea3beba456d7(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                vm.exit_call();
                s_i32_1 = __call_res?;
                l18 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                l19 = s_i32_1;
                vm.memory_copy(0, 0, l19, l17, 12i32, host)?;
                ops::i32_store(vm, 0, l19, 4u32, l18)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l11, l19, host)?;
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 44u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 44u32)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
    l23 = s_i32_0;
    l24 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l24, l23) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l22, ops::i32_mul(l24, 4i32)), 0u32)?;
            l25 = s_i32_0;
            'blk_11: {
                l26 = l25;
                s_i32_1 = ops::i32_load(vm, 0, l25, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_ea3beba456d7(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                vm.exit_call();
                s_i32_1 = __call_res?;
                l27 = s_i32_1;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                l28 = s_i32_1;
                vm.memory_copy(0, 0, l28, l26, 20i32, host)?;
                ops::i32_store(vm, 0, l28, 8u32, l27)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l20, l28, host)?;
            }
            l24 = ops::i32_add(l24, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 48u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 48u32)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    l32 = s_i32_0;
    l33 = 0i32;
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l33, l32) != 0 {
                break 'blk_12;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
            l34 = s_i32_0;
            'blk_14: {
                l35 = l34;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                'blk_15: {
                    if ops::i32_eq(s_i32_0, 0i32) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                        l36 = s_i32_0;
                        l37 = 0i32;
                        l38 = l36;
                        l39 = 0i32;
                        l40 = 0i32;
                        l41 = 0i32;
                        l42 = 0i32;
                        l43 = 0i32;
                        l44 = 0i32;
                        l45 = 0i64;
                        l46 = 0i64;
                        l47 = 0i64;
                        l48 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l49 = s_i32_1;
                        ops::i64_store(vm, 0, l49, 0u32, l47)?;
                        ops::i64_store(vm, 0, l49, 8u32, l48)?;
                        l50 = l49;
                        l51 = 0i64;
                        l52 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l53 = s_i32_1;
                        ops::i64_store(vm, 0, l53, 0u32, l51)?;
                        ops::i64_store(vm, 0, l53, 8u32, l52)?;
                        l54 = l53;
                        l55 = 0i32;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l56 = s_i32_1;
                        ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                        ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                        l57 = l56;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l58 = s_i32_1;
                        ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                        ops::i32_store(vm, 0, l58, 4u32, l57)?;
                        l59 = l58;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 44i32, host)?;
                        l60 = s_i32_1;
                        ops::i32_store(vm, 0, l60, 0u32, l41)?;
                        ops::i32_store8(vm, 0, l60, 4u32, l42)?;
                        ops::i32_store(vm, 0, l60, 8u32, l43)?;
                        ops::i32_store(vm, 0, l60, 12u32, l44)?;
                        ops::i64_store(vm, 0, l60, 16u32, l45)?;
                        ops::i64_store(vm, 0, l60, 24u32, l46)?;
                        ops::i32_store(vm, 0, l60, 32u32, l50)?;
                        ops::i32_store(vm, 0, l60, 36u32, l54)?;
                        ops::i32_store(vm, 0, l60, 40u32, l59)?;
                        l61 = l60;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l62 = s_i32_1;
                        ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                        ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                        l63 = l62;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l64 = s_i32_1;
                        ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                        ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                        l65 = l64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l66 = s_i32_1;
                        ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                        ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                        l67 = l66;
                        l68 = 0i32;
                        l69 = 0i64;
                        l70 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l71 = s_i32_1;
                        ops::i64_store(vm, 0, l71, 0u32, l69)?;
                        ops::i64_store(vm, 0, l71, 8u32, l70)?;
                        l72 = l71;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                        l73 = s_i32_1;
                        ops::i32_store8(vm, 0, l73, 0u32, l68)?;
                        ops::i32_store(vm, 0, l73, 4u32, l72)?;
                        l74 = l73;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l75 = s_i32_1;
                        ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                        ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                        l76 = l75;
                        l77 = 0i32;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l78 = s_i32_1;
                        ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                        ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                        l79 = l78;
                        l80 = 0i64;
                        l81 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l82 = s_i32_1;
                        ops::i64_store(vm, 0, l82, 0u32, l80)?;
                        ops::i64_store(vm, 0, l82, 8u32, l81)?;
                        l83 = l82;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                        l84 = s_i32_1;
                        ops::i32_store(vm, 0, l84, 0u32, l77)?;
                        ops::i32_store(vm, 0, l84, 4u32, l79)?;
                        ops::i32_store(vm, 0, l84, 8u32, l83)?;
                        l85 = l84;
                        l86 = 0i32;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l87 = s_i32_1;
                        ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                        ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                        l88 = l87;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l89 = s_i32_1;
                        ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                        ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                        l90 = l89;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l91 = s_i32_1;
                        ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                        ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                        l92 = l91;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l93 = s_i32_1;
                        ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                        ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                        l94 = l93;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l95 = s_i32_1;
                        ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
                        ops::i32_store(vm, 0, l95, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l95, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
                        l96 = l95;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l97 = s_i32_1;
                        ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                        ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                        l98 = l97;
                        l99 = 0i64;
                        l100 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l101 = s_i32_1;
                        ops::i64_store(vm, 0, l101, 0u32, l99)?;
                        ops::i64_store(vm, 0, l101, 8u32, l100)?;
                        l102 = l101;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
                        l103 = s_i32_1;
                        ops::i32_store8(vm, 0, l103, 0u32, l39)?;
                        ops::i32_store8(vm, 0, l103, 1u32, l40)?;
                        ops::i32_store(vm, 0, l103, 4u32, l61)?;
                        ops::i32_store(vm, 0, l103, 8u32, l63)?;
                        ops::i32_store(vm, 0, l103, 12u32, l65)?;
                        ops::i32_store(vm, 0, l103, 16u32, l67)?;
                        ops::i32_store(vm, 0, l103, 20u32, l74)?;
                        ops::i32_store(vm, 0, l103, 24u32, l76)?;
                        ops::i32_store(vm, 0, l103, 28u32, l85)?;
                        ops::i32_store(vm, 0, l103, 32u32, l86)?;
                        ops::i32_store(vm, 0, l103, 36u32, l88)?;
                        ops::i32_store(vm, 0, l103, 40u32, l90)?;
                        ops::i32_store(vm, 0, l103, 44u32, l92)?;
                        ops::i32_store(vm, 0, l103, 48u32, l94)?;
                        ops::i32_store(vm, 0, l103, 52u32, l96)?;
                        ops::i32_store(vm, 0, l103, 56u32, l98)?;
                        ops::i32_store(vm, 0, l103, 60u32, l102)?;
                        l104 = l103;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                        l105 = s_i32_1;
                        ops::i32_store(vm, 0, l105, 0u32, l37)?;
                        ops::i32_store(vm, 0, l105, 4u32, l38)?;
                        ops::i32_store(vm, 0, l105, 8u32, l104)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l29, l105, host)?;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                        l106 = s_i32_0;
                        l107 = 1i32;
                        l108 = 0i32;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l109 = s_i32_1;
                        ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
                        ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
                        l110 = l109;
                        l111 = 0i64;
                        l112 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l113 = s_i32_1;
                        ops::i64_store(vm, 0, l113, 0u32, l111)?;
                        ops::i64_store(vm, 0, l113, 8u32, l112)?;
                        l114 = l113;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                        l115 = s_i32_1;
                        ops::i32_store8(vm, 0, l115, 0u32, l108)?;
                        ops::i32_store(vm, 0, l115, 4u32, l110)?;
                        ops::i32_store(vm, 0, l115, 8u32, l114)?;
                        l116 = l115;
                        vm.enter_call()?;
                        let __call_res = Self::f_ea3beba456d7(vm, dispatch, g_map, c_map, l106, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l117 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                        l118 = s_i32_1;
                        ops::i32_store(vm, 0, l118, 0u32, l107)?;
                        ops::i32_store(vm, 0, l118, 4u32, l116)?;
                        ops::i32_store(vm, 0, l118, 8u32, l117)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l29, l118, host)?;
                    }
                }
            }
            l33 = ops::i32_add(l33, 1i32);
            continue 'blk_13;
            break 'blk_13;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l119 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l120 = l119;
            s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
            'blk_17: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l120, 8u32)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l121, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l122 = 0i32;
                            l123 = l1;
                            l124 = 0i64;
                            l125 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l126 = s_i32_0;
                            ops::i64_store(vm, 0, l126, 0u32, l124)?;
                            ops::i64_store(vm, 0, l126, 8u32, l125)?;
                            l127 = l126;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l128 = s_i32_0;
                            ops::i32_store(vm, 0, l128, 0u32, l122)?;
                            ops::i32_store(vm, 0, l128, 4u32, l123)?;
                            ops::i32_store(vm, 0, l128, 8u32, l127)?;
                            l119 = l128;
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l120, 4u32)?;
                    l129 = s_i32_0;
                }
            }
        } else {
        }
    }
    l130 = l0;
    l131 = l119;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
    l132 = s_i32_0;
    vm.memory_copy(0, 0, l132, l130, 64i32, host)?;
    ops::i32_store(vm, 0, l132, 28u32, l131)?;
    l133 = l132;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l5, host)?;
    l134 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
    l135 = s_i32_0;
    vm.memory_copy(0, 0, l135, l133, 64i32, host)?;
    ops::i32_store(vm, 0, l135, 36u32, l134)?;
    l136 = l135;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l11, host)?;
    l137 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
    l138 = s_i32_0;
    vm.memory_copy(0, 0, l138, l136, 64i32, host)?;
    ops::i32_store(vm, 0, l138, 40u32, l137)?;
    l139 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
    l140 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
    l141 = s_i32_0;
    vm.memory_copy(0, 0, l141, l139, 64i32, host)?;
    ops::i32_store(vm, 0, l141, 44u32, l140)?;
    l142 = l141;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l29, host)?;
    l143 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 64i32, host)?;
    l144 = s_i32_0;
    vm.memory_copy(0, 0, l144, l142, 64i32, host)?;
    ops::i32_store(vm, 0, l144, 48u32, l143)?;
    l145 = l144;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l145);
    }

    #[inline(never)]
    pub fn f_81af5b9e2b8d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_1: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_390cf961b6ef(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 0u32)?;
    l3 = ops::i64_add(s_i64_0, s_i64_1);
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    l4 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 16u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 16u32)?;
    l5 = ops::i64_add(s_i64_0, s_i64_1);
    s_i64_0 = ops::i64_load(vm, 0, l0, 24u32)?;
    s_i64_1 = ops::i64_load(vm, 0, l1, 24u32)?;
    l6 = ops::i64_add(s_i64_0, s_i64_1);
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 32u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 36u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l3)?;
    ops::i32_store(vm, 0, l9, 8u32, l4)?;
    ops::i64_store(vm, 0, l9, 16u32, l5)?;
    ops::i64_store(vm, 0, l9, 24u32, l6)?;
    ops::i32_store(vm, 0, l9, 32u32, l7)?;
    ops::i32_store(vm, 0, l9, 36u32, l8)?;
    l10 = l9;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_b1efcad15be7_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l0, 0i64) != 0 {
            l2 = 48i64;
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
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 20i64, host)?;
    l8 = s_i32_0;
    l9 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l9, 0i64)) != 0 {
                break 'blk_2;
            }
            l10 = l9;
            l11 = 10i64;
            'blk_4: {
                if ops::i64_eq(l11, 0i64) != 0 {
                    l12 = 0i32;
                    l13 = 0i64;
                    l14 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store8(vm, 0, l15, 0u32, l12)?;
                    ops::i64_store(vm, 0, l15, 8u32, l13)?;
                    ops::i32_store8(vm, 0, l15, 16u32, l14)?;
                    s_i32_0 = l15;
                } else {
                    l16 = 1i32;
                    s_i64_0 = ops::i64_rem_u(l10, l11)?;
                    l17 = s_i64_0;
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                    ops::i64_store(vm, 0, l19, 8u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 16u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            l21 = 0i64;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l20, 8u32)?;
                } else {
                    s_i64_0 = l21;
                }
            }
            l22 = s_i64_0;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(48i64, l22), host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
            l23 = l9;
            l24 = 10i64;
            'blk_6: {
                if ops::i64_eq(l24, 0i64) != 0 {
                    l25 = 0i32;
                    l26 = 0i64;
                    l27 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i64_store(vm, 0, l28, 8u32, l26)?;
                    ops::i32_store8(vm, 0, l28, 16u32, l27)?;
                    s_i32_0 = l28;
                } else {
                    l29 = 1i32;
                    s_i64_0 = ops::i64_div_u(l23, l24)?;
                    l30 = s_i64_0;
                    l31 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                    ops::i64_store(vm, 0, l32, 8u32, l30)?;
                    ops::i32_store8(vm, 0, l32, 16u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            l34 = 0i64;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
                } else {
                    s_i64_0 = l34;
                }
            }
            l9 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l37 = ops::i64_extend_i32_u(s_i32_0);
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l37, 0i64)) != 0 {
                break 'blk_8;
            }
            l37 = ops::i64_sub(l37, 1i64);
            l38 = l35;
            l39 = l37;
            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
            'blk_10: {
                if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l38, l39, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = l42;
                } else {
                    l43 = 0i32;
                    l44 = 0i64;
                    l45 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l46 = s_i32_0;
                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                    l47 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store8(vm, 0, l48, 0u32, l43)?;
                    ops::i32_store(vm, 0, l48, 4u32, l47)?;
                    s_i32_0 = l48;
                }
            }
            l49 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l50 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l36, l50, host)?;
                } else {
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l36, host)?;
    l51 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l51;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
    }

    #[inline(never)]
    pub fn f_b1efcad15be7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b1efcad15be7_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_bba7dbdee118(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 32i64;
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
            l6 = 9i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l8, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l9 = 13i64;
                    l10 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_1;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l11, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l12 = 10i64;
                            l13 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l14 = s_i32_1;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l14, host)?;
                        }
                    }
                }
            }
        }
    }
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_fb9486417dee(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    l6 = l2;
    'blk_1: {
        if ops::i64_le_u(l5, l6) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = ops::i64_le_u(l6, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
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
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_a2c4533fb3ac_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            break 'blk_1;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l17 = l2;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l17, l3)) != 0 {
                break 'blk_6;
            }
            l18 = l0;
            l19 = ops::i64_sub(l17, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l20 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l18, l19, host)?;
                    l21 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                    s_i32_0 = l22;
                } else {
                    l23 = 0i32;
                    l24 = 0i64;
                    l25 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l23)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_6;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l30, host)?;
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l17 = ops::i64_sub(l17, 1i64);
                        } else {
                            break 'blk_6;
                        }
                    }
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l31 = l0;
    l32 = l3;
    l33 = l17;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l31;
    let __t1 = l32;
    let __t2 = l33;
    return dispatch.tail_step_p_i32_i64_i64_ret_i32(c_map, 4usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_a2c4533fb3ac(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a2c4533fb3ac_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0bf382073397_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
                    l17 = s_i32_0;
                    l18 = 32i64;
                    l19 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_1;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l20, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = 9i64;
                            l22 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_1;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l23, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            break 'blk_1;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l24 = l0;
    l25 = l3;
    l26 = l2;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l24;
    let __t1 = l25;
    let __t2 = l26;
    return dispatch.tail_step_p_i32_i64_i64_ret_i32(c_map, 5usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_0bf382073397(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0bf382073397_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9a594501487b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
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
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l3, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l3, host)?;
    l6 = s_i32_0;
    l7 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l3)) != 0 {
                break 'blk_2;
            }
            l8 = l2;
            l9 = l7;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 0i32;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                }
            }
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_2;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                    l20 = s_i32_0;
                    l21 = 13i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l23, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l24 = l2;
                            l25 = ops::i64_add(l7, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
                            'blk_7: {
                                if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l26 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l24, l25, host)?;
                                    l27 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                                    s_i32_0 = l28;
                                } else {
                                    l29 = 0i32;
                                    l30 = 0i64;
                                    l31 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                    l33 = l32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l34 = s_i32_0;
                                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                    s_i32_0 = l34;
                                }
                            }
                            l35 = 1i32;
                            l36 = 10i64;
                            l37 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l38 = s_i32_1;
                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                            l39 = l38;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l40 = s_i32_1;
                            ops::i32_store8(vm, 0, l40, 0u32, l35)?;
                            ops::i32_store(vm, 0, l40, 4u32, l39)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l40, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l41 = 10i64;
                            l42 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l43 = s_i32_1;
                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l43, host)?;
                            l7 = ops::i64_add(l7, 2i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l20, host)?;
                            l7 = ops::i64_add(l7, 1i64);
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l44 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
    l45 = ops::i64_extend_i32_u(s_i32_0);
    'blk_9: {
        if ops::i64_gt_u(l45, 0i64) != 0 {
            l46 = l44;
            l47 = ops::i64_sub(l45, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
            'blk_10: {
                if ops::i64_lt_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l48 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l46, l47, host)?;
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
            l57 = 1i32;
            l58 = 10i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l62 = s_i32_1;
            ops::i32_store8(vm, 0, l62, 0u32, l57)?;
            ops::i32_store(vm, 0, l62, 4u32, l61)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l62, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            s_i64_0 = ops::i64_sub(l45, 1i64);
        } else {
            s_i64_0 = l45;
        }
    }
    l63 = s_i64_0;
    l64 = l44;
    l65 = 0i64;
    l66 = l63;
    'blk_12: {
        if ops::i64_le_u(l65, l66) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
            s_i32_0 = ops::i64_le_u(l66, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l67 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l64, l65, l66, host)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l67)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            s_i32_0 = l69;
        } else {
            l70 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            l72 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l70)?;
            ops::i32_store(vm, 0, l73, 4u32, l72)?;
            s_i32_0 = l73;
        }
    }
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
    l76 = l75;
    s_i32_0 = ops::i32_load8_u(vm, 0, l74, 0u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
        } else {
            s_i32_0 = l76;
        }
    }
    l77 = s_i32_0;
    l78 = 10i64;
    l79 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
    ops::i32_store(vm, 0, l82, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l82, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l82, 16u32, l81)?;
    l83 = l82;
    l84 = l77;
    s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
    l85 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    l86 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l87 = s_i32_0;
    'blk_15: {
        if ops::i64_eq(l85, 0i64) != 0 {
            l88 = 0i64;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l88, l86)) != 0 {
                        break 'blk_16;
                    }
                    s_i64_3 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l88, 1i64, host)?;
                    s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l84, l88, s_i64_3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l87, s_i32_1, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l88, 1i64, host)?;
                    l88 = s_i64_0;
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
        } else {
            l89 = 0i64;
            vm.deduct_1(host)?;
            l90 = 0i64;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    'blk_20: {
                        if ops::i64_le_u(l85, l86) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l86, l85, host)?;
                            s_i32_0 = ops::i64_le_u(l90, s_i64_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_18;
                    }
                    s_i64_2 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l90, l85, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l84, l90, s_i64_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l83, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l84, l89, l90, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l87, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l90, l85, host)?;
                            l90 = s_i64_0;
                            l89 = l90;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l90, 1i64, host)?;
                            l90 = s_i64_0;
                        }
                    }
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l84, l89, l86, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l87, s_i32_1, host)?;
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l87, host)?;
    l91 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l92 = s_i32_0;
    l93 = l91;
    s_i32_0 = ops::i32_load(vm, 0, l93, 0u32)?;
    l94 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l93, 4u32)?;
    l95 = s_i32_0;
    l96 = 0i32;
    'blk_22: {
        'blk_23: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l96, l95) != 0 {
                break 'blk_22;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l94, ops::i32_mul(l96, 4i32)), 0u32)?;
            l97 = s_i32_0;
            'blk_24: {
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l97, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l92, s_i32_1, host)?;
            }
            l96 = ops::i32_add(l96, 1i32);
            continue 'blk_23;
            break 'blk_23;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l92, host)?;
    l98 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l98);
    }

    #[inline(never)]
    pub fn f_3b6f52475ba7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), l3) != 0 {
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
            l6 = l0;
            l7 = l5;
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            'blk_4: {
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
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l18 = s_i32_0;
                    l19 = l1;
                    l20 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l21 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l19, l20, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                            ops::i32_store8(vm, 0, l23, 1u32, l22)?;
                            s_i32_0 = l23;
                        } else {
                            l24 = 0i32;
                            l25 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l26 = s_i32_0;
                            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
                            ops::i32_store8(vm, 0, l26, 1u32, l25)?;
                            s_i32_0 = l26;
                        }
                    }
                    l27 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 1u32)?;
                            l28 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l18, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l28, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                        }
                    }
                }
            }
            l29 = s_i32_0;
            'blk_8: {
                if ops::i32_eqz(l29) != 0 {
                    l30 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l30);
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l31 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_da076aa1ac11(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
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
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l5, 0i64) != 0 {
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l6);
        } else {
        }
    }
    'blk_2: {
        if ops::i64_lt_u(l4, l5) != 0 {
            l7 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = ops::i64_sub(l4, l5);
    l9 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_le_u(l9, l8)) != 0 {
                break 'blk_3;
            }
            l10 = 1i32;
            l11 = 0i64;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l11, l5) != 0 {
                            s_i32_0 = l10;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    l12 = l0;
                    l13 = ops::i64_add(l9, l11);
                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                    'blk_8: {
                        if ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l14 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l12, l13, host)?;
                            l15 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                            ops::i32_store(vm, 0, l16, 4u32, l15)?;
                            s_i32_0 = l16;
                        } else {
                            l17 = 0i32;
                            l18 = 0i64;
                            l19 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l20 = s_i32_0;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            l21 = l20;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store8(vm, 0, l22, 0u32, l17)?;
                            ops::i32_store(vm, 0, l22, 4u32, l21)?;
                            s_i32_0 = l22;
                        }
                    }
                    l23 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                            l24 = s_i32_0;
                            l25 = l1;
                            l26 = l11;
                            s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
                            'blk_10: {
                                if ops::i64_lt_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l27 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l25, l26, host)?;
                                    l28 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                                    ops::i32_store8(vm, 0, l29, 1u32, l28)?;
                                    s_i32_0 = l29;
                                } else {
                                    l30 = 0i32;
                                    l31 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                                    ops::i32_store8(vm, 0, l32, 1u32, l31)?;
                                    s_i32_0 = l32;
                                }
                            }
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = 0i32;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 1u32)?;
                                    l34 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
                                    l35 = s_i32_0;
                                    l36 = 127i64;
                                    l37 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l38 = s_i32_1;
                                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l35, l38, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 0i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l35, host)?;
                                            l39 = s_i32_0;
                                            l40 = 0i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 1u32)?;
                                                } else {
                                                    s_i32_0 = l40;
                                                }
                                            }
                                            l41 = s_i32_0;
                                            'blk_14: {
                                                if l2 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l41, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l34, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l41, l34, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l42 = s_i32_0;
                    'blk_15: {
                        if ops::i32_eqz(l42) != 0 {
                            l10 = 0i32;
                        } else {
                        }
                    }
                    l11 = ops::i64_add(l11, 1i64);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_16: {
                if l10 != 0 {
                    l43 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l43);
                } else {
                }
            }
            l9 = ops::i64_add(l9, 1i64);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l44 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l44);
    }

    #[inline(never)]
    pub fn f_c3e3bb93a95c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), l4) != 0 {
            l5 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l5);
        } else {
        }
    }
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l4)) != 0 {
                break 'blk_2;
            }
            l7 = l0;
            l8 = l6;
            s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l9 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                    ops::i32_store(vm, 0, l11, 4u32, l10)?;
                    s_i32_0 = l11;
                } else {
                    l12 = 0i32;
                    l13 = 0i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store8(vm, 0, l17, 0u32, l12)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    s_i32_0 = l17;
                }
            }
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                    l19 = s_i32_0;
                    l20 = l1;
                    l21 = l6;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l21, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l22 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                            ops::i32_store8(vm, 0, l24, 1u32, l23)?;
                            s_i32_0 = l24;
                        } else {
                            l25 = 0i32;
                            l26 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                            ops::i32_store8(vm, 0, l27, 1u32, l26)?;
                            s_i32_0 = l27;
                        }
                    }
                    l28 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 1u32)?;
                            l29 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l19, host)?;
                            l30 = s_i32_0;
                            l31 = 127i64;
                            l32 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l33 = s_i32_1;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, l33, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 0i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l30, host)?;
                                    l34 = s_i32_0;
                                    l35 = 0i32;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 1u32)?;
                                        } else {
                                            s_i32_0 = l35;
                                        }
                                    }
                                    l36 = s_i32_0;
                                    'blk_10: {
                                        if l2 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l36, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l29, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l36, l29, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l37 = s_i32_0;
            'blk_11: {
                if ops::i32_eqz(l37) != 0 {
                    l38 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l38);
                } else {
                }
            }
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l39 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_8aaabd192ebd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l3)) != 0 {
                break 'blk_1;
            }
            l5 = l2;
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
            l16 = 1i32;
            l17 = 42i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l21 = s_i32_1;
            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
            ops::i32_store(vm, 0, l21, 4u32, l20)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l21, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                    break 'blk_1;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l2, l4, l3, host)?;
    l22 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l22;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
    }

    #[inline(never)]
    pub fn f_8aaabd192ebd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8aaabd192ebd_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_434d91376e36_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            l4 = l2;
            l5 = ops::i64_sub(l3, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
                    l10 = 0i64;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                }
            }
            l15 = 1i32;
            l16 = 42i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l20 = s_i32_1;
            ops::i32_store8(vm, 0, l20, 0u32, l15)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l20, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l3 = ops::i64_sub(l3, 1i64);
                } else {
                    break 'blk_1;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l2, 0i64, l3, host)?;
    l21 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l21;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
    }

    #[inline(never)]
    pub fn f_434d91376e36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_434d91376e36_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dfcaeaaaae7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut l18: i64 = 0i64;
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
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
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
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    l4 = l1;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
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
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = 1i32;
            l18 = 47i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l22 = s_i32_1;
            ops::i32_store8(vm, 0, l22, 0u32, l17)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l22, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l23 = l0;
                    l24 = ops::i64_add(l5, 1i64);
                    s_i32_1 = ops::i32_load(vm, 0, l23, 4u32)?;
                    'blk_5: {
                        if ops::i64_lt_u(l24, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l25 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l23, l24, host)?;
                            l26 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store8(vm, 0, l27, 0u32, l25)?;
                            ops::i32_store(vm, 0, l27, 4u32, l26)?;
                            s_i32_0 = l27;
                        } else {
                            l28 = 0i32;
                            l29 = 0i64;
                            l30 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l31 = s_i32_0;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            l32 = l31;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l28)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            s_i32_0 = l33;
                        }
                    }
                    l34 = 1i32;
                    l35 = 42i64;
                    l36 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l37 = s_i32_1;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l39 = s_i32_1;
                    ops::i32_store8(vm, 0, l39, 0u32, l34)?;
                    ops::i32_store(vm, 0, l39, 4u32, l38)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l39, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    l5 = ops::i64_add(l5, 2i64);
                } else {
                    l40 = l0;
                    l41 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l41, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l42 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l40, l41, host)?;
                            l43 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                            s_i32_0 = l44;
                        } else {
                            l45 = 0i32;
                            l46 = 0i64;
                            l47 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i64_store(vm, 0, l48, 0u32, l46)?;
                            ops::i64_store(vm, 0, l48, 8u32, l47)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store8(vm, 0, l50, 0u32, l45)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            s_i32_0 = l50;
                        }
                    }
                    l51 = 1i32;
                    l52 = 42i64;
                    l53 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_1;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l56 = s_i32_1;
                    ops::i32_store8(vm, 0, l56, 0u32, l51)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l56, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l57 = l0;
                            l58 = ops::i64_add(l5, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                            'blk_9: {
                                if ops::i64_lt_u(l58, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l59 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l57, l58, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                    s_i32_0 = l61;
                                } else {
                                    l62 = 0i32;
                                    l63 = 0i64;
                                    l64 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i64_store(vm, 0, l65, 0u32, l63)?;
                                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                    l66 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l67 = s_i32_0;
                                    ops::i32_store8(vm, 0, l67, 0u32, l62)?;
                                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                                    s_i32_0 = l67;
                                }
                            }
                            l68 = 1i32;
                            l69 = 47i64;
                            l70 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l71 = s_i32_1;
                            ops::i64_store(vm, 0, l71, 0u32, l69)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l71, 8u32, l70)?;
                            l72 = l71;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l73 = s_i32_1;
                            ops::i32_store8(vm, 0, l73, 0u32, l68)?;
                            ops::i32_store(vm, 0, l73, 4u32, l72)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l73, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l4 = ops::i64_sub(l4, 1i64);
                            'blk_11: {
                                if ops::i64_eq(l4, 0i64) != 0 {
                                    l74 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, 0i64, l5, host)?;
                                    l75 = s_i32_0;
                                    l76 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l5, 2i64), l3, host)?;
                                    l77 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                                    ops::i32_store(vm, 0, l78, 4u32, l77)?;
                                    l79 = l78;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l80 = s_i32_0;
                                    ops::i64_store(vm, 0, l80, 0u32, l74)?;
                                    ops::i32_store(vm, 0, l80, 8u32, l75)?;
                                    ops::i32_store(vm, 0, l80, 12u32, l79)?;
                                    l81 = l80;
                                    vm.deduct_1(host)?;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l81);
                                } else {
                                }
                            }
                            l5 = ops::i64_add(l5, 2i64);
                        } else {
                            l5 = ops::i64_add(l5, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l82 = l4;
    l83 = l0;
    l84 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    l86 = l85;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l87 = s_i32_0;
    ops::i32_store8(vm, 0, l87, 0u32, l84)?;
    ops::i32_store(vm, 0, l87, 4u32, l86)?;
    l88 = l87;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i64_store(vm, 0, l89, 0u32, l82)?;
    ops::i32_store(vm, 0, l89, 8u32, l83)?;
    ops::i32_store(vm, 0, l89, 12u32, l88)?;
    l90 = l89;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l90);
    }

    #[inline(never)]
    pub fn f_d4770f9763f2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = 58i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l8, 16u32, 58i32)?;
            ops::i32_store8(vm, 0, l8, 17u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l8, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 47i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l11, 16u32, 47i32)?;
            ops::i32_store8(vm, 0, l11, 17u32, 47i32)?;
            ops::i32_store8(vm, 0, l11, 18u32, 33i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l11, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l1, s_i32_1, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 35i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l14 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_aa58829ed814(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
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
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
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
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l6 = ops::i64_extend_i32_u(s_i32_0);
    l7 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l6)) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l7;
            s_i32_1 = ops::i32_load(vm, 0, l8, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l9, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l10)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = l12;
                } else {
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            l21 = l20;
            l22 = 0i64;
            s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l23 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l21, l22, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store8(vm, 0, l25, 0u32, l23)?;
                    ops::i32_store(vm, 0, l25, 4u32, l24)?;
                    s_i32_0 = l25;
                } else {
                    l26 = 0i32;
                    l27 = 0i64;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l33, host)?;
                    l34 = s_i32_0;
                    l35 = 32i64;
                    l36 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l37 = s_i32_1;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l34, l37, host)?;
                    'blk_7: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l38 = 9i64;
                            l39 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l40 = s_i32_1;
                            ops::i64_store(vm, 0, l40, 0u32, l38)?;
                            ops::i64_store(vm, 0, l40, 8u32, l39)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l34, l40, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
            l42 = s_i32_0;
            'blk_8: {
                if ops::i64_gt_u(l4, 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l42, l4, host)?;
                    l43 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l43, 0u32)?;
                    l4 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l43, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l45 = 3i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_1;
                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                            l47 = l46;
                            l48 = l5;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l42, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                            l49 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l50 = s_i32_1;
                            ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                            l51 = l50;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l52 = s_i32_1;
                            ops::i32_store(vm, 0, l52, 0u32, l45)?;
                            ops::i32_store(vm, 0, l52, 4u32, l47)?;
                            ops::i32_store(vm, 0, l52, 8u32, l51)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l52, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l53, host)?;
                            l54 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                            'blk_10: {
                                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l55 = 46i64;
                                    l56 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l57 = s_i32_1;
                                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                                    l58 = l57;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l59 = s_i32_1;
                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                    ops::i32_store(vm, 0, l59, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l59, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l59, 16u32, l58)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l54, l59, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l60 = 59i64;
                                            l61 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l62 = s_i32_1;
                                            ops::i64_store(vm, 0, l62, 0u32, l60)?;
                                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                            l63 = l62;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                            l64 = s_i32_1;
                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                            ops::i32_store(vm, 0, l64, 4u32, 1i32)?;
                                            ops::i32_store(vm, 0, l64, 8u32, 1i32)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l64, 16u32, l63)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l54, l64, host)?;
                                            'blk_12: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l54, l1, host)?;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l65 = 3i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l66 = s_i32_1;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    l67 = l66;
                                    l68 = l5;
                                    s_i32_1 = ops::i32_load(vm, 0, l43, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_1, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                    l69 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l70 = s_i32_1;
                                    ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                                    l71 = l70;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l72 = s_i32_1;
                                    ops::i32_store(vm, 0, l72, 0u32, l65)?;
                                    ops::i32_store(vm, 0, l72, 4u32, l67)?;
                                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l72, host)?;
                                } else {
                                    l73 = 0i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l74 = s_i32_1;
                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                    l75 = l74;
                                    l76 = 0i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l77 = s_i32_1;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                                    l78 = l77;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l79 = s_i32_1;
                                    ops::i32_store8(vm, 0, l79, 0u32, l76)?;
                                    ops::i32_store(vm, 0, l79, 4u32, l78)?;
                                    l80 = l79;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l81 = s_i32_1;
                                    ops::i32_store(vm, 0, l81, 0u32, l73)?;
                                    ops::i32_store(vm, 0, l81, 4u32, l75)?;
                                    ops::i32_store(vm, 0, l81, 8u32, l80)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l81, host)?;
                                }
                            }
                        }
                    }
                } else {
                    'blk_14: {
                        if ops::i64_eq(l7, 0i64) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l1, s_i32_1, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                                    l82 = s_i32_1;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l82, 16u32, 35i32)?;
                                    ops::i32_store8(vm, 0, l82, 17u32, 33i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l82, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_16: {
                        if s_i32_0 != 0 {
                            l83 = 1i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l84 = s_i32_1;
                            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                            ops::i32_store(vm, 0, l84, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l84, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                            l85 = l84;
                            l86 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l87 = s_i32_1;
                            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                            l88 = l87;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l89 = s_i32_1;
                            ops::i32_store8(vm, 0, l89, 0u32, l86)?;
                            ops::i32_store(vm, 0, l89, 4u32, l88)?;
                            l90 = l89;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l91 = s_i32_1;
                            ops::i32_store(vm, 0, l91, 0u32, l83)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l91, 4u32, l85)?;
                            ops::i32_store(vm, 0, l91, 8u32, l90)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l91, host)?;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
                            l92 = s_i32_1;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l92, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l92, 16u32, 47i32)?;
                            ops::i32_store8(vm, 0, l92, 17u32, 47i32)?;
                            ops::i32_store8(vm, 0, l92, 18u32, 33i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l92, host)?;
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l42, 3i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                                    l93 = s_i32_0;
                                    l94 = 2i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l93, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                    l95 = s_i32_1;
                                    l96 = 0i32;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l97 = s_i32_1;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l99 = s_i32_1;
                                    ops::i32_store8(vm, 0, l99, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l99, 4u32, l98)?;
                                    l100 = l99;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l101 = s_i32_1;
                                    ops::i32_store(vm, 0, l101, 0u32, l94)?;
                                    ops::i32_store(vm, 0, l101, 4u32, l95)?;
                                    ops::i32_store(vm, 0, l101, 8u32, l100)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l101, host)?;
                                } else {
                                    l102 = 58i64;
                                    l103 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l104 = s_i32_1;
                                    ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                    ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                    l105 = l104;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l106 = s_i32_1;
                                    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
                                    ops::i32_store(vm, 0, l106, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l106, 8u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l106, 16u32, l105)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l42, l106, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            l107 = 3i32;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l108 = s_i32_1;
                                            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                                            ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                                            l109 = l108;
                                            l110 = l41;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l111 = s_i32_1;
                                            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
                                            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
                                            l112 = l111;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l113 = s_i32_1;
                                            ops::i32_store8(vm, 0, l113, 0u32, l110)?;
                                            ops::i32_store(vm, 0, l113, 4u32, l112)?;
                                            l114 = l113;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                            l115 = s_i32_1;
                                            ops::i32_store(vm, 0, l115, 0u32, l107)?;
                                            ops::i32_store(vm, 0, l115, 4u32, l109)?;
                                            ops::i32_store(vm, 0, l115, 8u32, l114)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l115, host)?;
                                        } else {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                                            l116 = s_i32_1;
                                            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                            ops::i32_store(vm, 0, l116, 4u32, 2i32)?;
                                            ops::i32_store(vm, 0, l116, 8u32, 2i32)?;
                                            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                            ops::i32_store8(vm, 0, l116, 16u32, 58i32)?;
                                            ops::i32_store8(vm, 0, l116, 17u32, 32i32)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l116, host)?;
                                            'blk_19: {
                                                if s_i32_0 != 0 {
                                                    s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l42, 2i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                                                    l117 = s_i32_0;
                                                    l118 = 3i32;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l119 = s_i32_1;
                                                    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                                                    ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                                                    l120 = l119;
                                                    l121 = l41;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l117, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                    l122 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l123 = s_i32_1;
                                                    ops::i32_store8(vm, 0, l123, 0u32, l121)?;
                                                    ops::i32_store(vm, 0, l123, 4u32, l122)?;
                                                    l124 = l123;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                    l125 = s_i32_1;
                                                    ops::i32_store(vm, 0, l125, 0u32, l118)?;
                                                    ops::i32_store(vm, 0, l125, 4u32, l120)?;
                                                    ops::i32_store(vm, 0, l125, 8u32, l124)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l125, host)?;
                                                } else {
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                                                    l126 = s_i32_1;
                                                    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
                                                    ops::i32_store(vm, 0, l126, 4u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l126, 8u32, 2i32)?;
                                                    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
                                                    ops::i32_store8(vm, 0, l126, 16u32, 47i32)?;
                                                    ops::i32_store8(vm, 0, l126, 17u32, 47i32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l126, host)?;
                                                    'blk_20: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l42, 2i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                                                            l127 = s_i32_0;
                                                            l128 = 3i32;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l129 = s_i32_1;
                                                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                            l130 = l129;
                                                            l131 = l41;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l127, host)?;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                            l132 = s_i32_1;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l133 = s_i32_1;
                                                            ops::i32_store8(vm, 0, l133, 0u32, l131)?;
                                                            ops::i32_store(vm, 0, l133, 4u32, l132)?;
                                                            l134 = l133;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l135 = s_i32_1;
                                                            ops::i32_store(vm, 0, l135, 0u32, l128)?;
                                                            ops::i32_store(vm, 0, l135, 4u32, l130)?;
                                                            ops::i32_store(vm, 0, l135, 8u32, l134)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l135, host)?;
                                                        } else {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l1, s_i32_1, host)?;
                                                            'blk_21: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                                                                    l136 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
                                                                    ops::i32_store(vm, 0, l136, 4u32, 1i32)?;
                                                                    ops::i32_store(vm, 0, l136, 8u32, 1i32)?;
                                                                    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
                                                                    ops::i32_store8(vm, 0, l136, 16u32, 35i32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l136, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_22: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l42, 1i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                                                                    l137 = s_i32_0;
                                                                    l138 = 3i32;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                    l139 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                                                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                                                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                                                    l140 = l139;
                                                                    l141 = l41;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l137, host)?;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                                    l142 = s_i32_1;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                    l143 = s_i32_1;
                                                                    ops::i32_store8(vm, 0, l143, 0u32, l141)?;
                                                                    ops::i32_store(vm, 0, l143, 4u32, l142)?;
                                                                    l144 = l143;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                    l145 = s_i32_1;
                                                                    ops::i32_store(vm, 0, l145, 0u32, l138)?;
                                                                    ops::i32_store(vm, 0, l145, 4u32, l140)?;
                                                                    ops::i32_store(vm, 0, l145, 8u32, l144)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l145, host)?;
                                                                } else {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l1, s_i32_1, host)?;
                                                                    'blk_23: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                                                                            l146 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                                                            ops::i32_store(vm, 0, l146, 4u32, 2i32)?;
                                                                            ops::i32_store(vm, 0, l146, 8u32, 2i32)?;
                                                                            ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                                                            ops::i32_store8(vm, 0, l146, 16u32, 47i32)?;
                                                                            ops::i32_store8(vm, 0, l146, 17u32, 42i32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l42, l146, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_24: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_2 = ops::i32_load(vm, 0, l42, 4u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l42, 2i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                                                                            l147 = s_i32_0;
                                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l147, 1i64, host)?;
                                                                            l148 = s_i32_0;
                                                                            s_i64_0 = ops::i64_load(vm, 0, l148, 0u32)?;
                                                                            l4 = s_i64_0;
                                                                            l5 = l41;
                                                                            s_i32_0 = ops::i32_load(vm, 0, l148, 12u32)?;
                                                                            l149 = s_i32_0;
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l149, 0u32)?;
                                                                            'blk_25: {
                                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                                    l150 = 3i32;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                    l151 = s_i32_1;
                                                                                    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
                                                                                    l152 = l151;
                                                                                    l153 = l41;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l147, host)?;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                                                    l154 = s_i32_1;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                                    l155 = s_i32_1;
                                                                                    ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                                    ops::i32_store(vm, 0, l155, 4u32, l154)?;
                                                                                    l156 = l155;
                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                    l157 = s_i32_1;
                                                                                    ops::i32_store(vm, 0, l157, 0u32, l150)?;
                                                                                    ops::i32_store(vm, 0, l157, 4u32, l152)?;
                                                                                    ops::i32_store(vm, 0, l157, 8u32, l156)?;
                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l157, host)?;
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l149, 4u32)?;
                                                                                    l158 = s_i32_0;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l158, host)?;
                                                                                    l159 = s_i32_0;
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l159, 4u32)?;
                                                                                    'blk_26: {
                                                                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                                                            s_i32_0 = 1i32;
                                                                                        } else {
                                                                                            l160 = 46i64;
                                                                                            l161 = 0i64;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                            l162 = s_i32_1;
                                                                                            ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                                                                            ops::i64_store(vm, 0, l162, 8u32, l161)?;
                                                                                            l163 = l162;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                                                            l164 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l164, 4u32, 1i32)?;
                                                                                            ops::i32_store(vm, 0, l164, 8u32, 1i32)?;
                                                                                            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
                                                                                            ops::i32_store(vm, 0, l164, 16u32, l163)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l159, l164, host)?;
                                                                                            'blk_27: {
                                                                                                if s_i32_0 != 0 {
                                                                                                    s_i32_0 = 1i32;
                                                                                                } else {
                                                                                                    l165 = 59i64;
                                                                                                    l166 = 0i64;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                    l167 = s_i32_1;
                                                                                                    ops::i64_store(vm, 0, l167, 0u32, l165)?;
                                                                                                    ops::i64_store(vm, 0, l167, 8u32, l166)?;
                                                                                                    l168 = l167;
                                                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                                                                    l169 = s_i32_1;
                                                                                                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                                                                                                    ops::i32_store(vm, 0, l169, 4u32, 1i32)?;
                                                                                                    ops::i32_store(vm, 0, l169, 8u32, 1i32)?;
                                                                                                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                                                                                                    ops::i32_store(vm, 0, l169, 16u32, l168)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l159, l169, host)?;
                                                                                                    'blk_28: {
                                                                                                        if s_i32_0 != 0 {
                                                                                                            s_i32_0 = 1i32;
                                                                                                        } else {
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l159, l1, host)?;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    'blk_29: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l170 = 3i32;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                            l171 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                                                                                            vm.deduct_1(host)?;
                                                                                            ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                                                                                            l172 = l171;
                                                                                            l173 = l41;
                                                                                            s_i32_1 = ops::i32_load(vm, 0, l148, 8u32)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, s_i32_1, host)?;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_1, host)?;
                                                                                            l174 = s_i32_1;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                                            l175 = s_i32_1;
                                                                                            ops::i32_store8(vm, 0, l175, 0u32, l173)?;
                                                                                            ops::i32_store(vm, 0, l175, 4u32, l174)?;
                                                                                            l176 = l175;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                            l177 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l177, 0u32, l170)?;
                                                                                            ops::i32_store(vm, 0, l177, 4u32, l172)?;
                                                                                            ops::i32_store(vm, 0, l177, 8u32, l176)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l177, host)?;
                                                                                        } else {
                                                                                            l178 = 0i32;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                            l179 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l179, 0u32, ops::i32_add(l179, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l179, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l179, 8u32, 0i32)?;
                                                                                            vm.deduct_1(host)?;
                                                                                            ops::i32_store(vm, 0, l179, 12u32, 1i32)?;
                                                                                            l180 = l179;
                                                                                            l181 = 0i32;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                            l182 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                                                                                            l183 = l182;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                                            l184 = s_i32_1;
                                                                                            ops::i32_store8(vm, 0, l184, 0u32, l181)?;
                                                                                            ops::i32_store(vm, 0, l184, 4u32, l183)?;
                                                                                            l185 = l184;
                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                                            l186 = s_i32_1;
                                                                                            ops::i32_store(vm, 0, l186, 0u32, l178)?;
                                                                                            ops::i32_store(vm, 0, l186, 4u32, l180)?;
                                                                                            ops::i32_store(vm, 0, l186, 8u32, l185)?;
                                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l186, host)?;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        } else {
                                                                            l187 = 0i32;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l188 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                                                                            ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                                                                            l189 = l188;
                                                                            l190 = 0i32;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                            l191 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                                                            ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                                                            l192 = l191;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                                            l193 = s_i32_1;
                                                                            ops::i32_store8(vm, 0, l193, 0u32, l190)?;
                                                                            ops::i32_store(vm, 0, l193, 4u32, l192)?;
                                                                            l194 = l193;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                                            l195 = s_i32_1;
                                                                            ops::i32_store(vm, 0, l195, 0u32, l187)?;
                                                                            ops::i32_store(vm, 0, l195, 4u32, l189)?;
                                                                            ops::i32_store(vm, 0, l195, 8u32, l194)?;
                                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l195, host)?;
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
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l3, host)?;
    l196 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l196);
    }

    #[inline(never)]
    pub fn f_702306420d8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l18: i32 = 0i32;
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
    l2 = s_i32_0;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l15 = s_i32_0;
            ops::i32_store8(vm, 0, l15, 0u32, l12)?;
            ops::i32_store(vm, 0, l15, 4u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l9)?;
            ops::i32_store(vm, 0, l17, 4u32, l11)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l8)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            s_i32_0 = l19;
        }
    }
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l21 = s_i32_0;
            l22 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = 0i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
        }
    }
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_b0995b75d844(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    l17 = 32i64;
                    l18 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_1;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l16, l19, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            break 'blk_1;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = l3;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_1242b8b3a93b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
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
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            l4 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l7, 18u32, 98i32)?;
    ops::i32_store8(vm, 0, l7, 19u32, 32i32)?;
    ops::i32_store8(vm, 0, l7, 20u32, 118i32)?;
    ops::i32_store8(vm, 0, l7, 21u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, 4i64, ops::i64_extend_i32_u(s_i32_2), host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 98i32)?;
    ops::i32_store8(vm, 0, l12, 19u32, 32i32)?;
    ops::i32_store8(vm, 0, l12, 20u32, 100i32)?;
    ops::i32_store8(vm, 0, l12, 21u32, 99i32)?;
    ops::i32_store8(vm, 0, l12, 22u32, 47i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l13 = 7i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l14 = ops::i64_extend_i32_u(s_i32_0);
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l13, l14)) != 0 {
                        break 'blk_4;
                    }
                    l15 = l0;
                    l16 = l13;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l16, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l17 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                            s_i32_0 = l19;
                        } else {
                            l20 = 0i32;
                            l21 = 0i64;
                            l22 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l23 = s_i32_0;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            l24 = l23;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l20)?;
                            ops::i32_store(vm, 0, l25, 4u32, l24)?;
                            s_i32_0 = l25;
                        }
                    }
                    l26 = 1i32;
                    l27 = 32i64;
                    l28 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l29 = s_i32_1;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l31 = s_i32_1;
                    ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                    ops::i32_store(vm, 0, l31, 4u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l31, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l32 = ops::i64_add(l13, 1i64);
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, l32, l14, host)?;
                            l33 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
                            l34 = s_i32_1;
                            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                            ops::i32_store(vm, 0, l34, 4u32, 2i32)?;
                            ops::i32_store(vm, 0, l34, 8u32, 2i32)?;
                            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l34, 16u32, 118i32)?;
                            ops::i32_store8(vm, 0, l34, 17u32, 47i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l33, l34, host)?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l35 = 1i32;
                                    l36 = l33;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                    l38 = l37;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l38);
                                } else {
                                }
                            }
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
                    l13 = ops::i64_add(l13, 1i64);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
        } else {
        }
    }
    l44 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l47 = s_i32_0;
    ops::i32_store8(vm, 0, l47, 0u32, l44)?;
    ops::i32_store(vm, 0, l47, 4u32, l46)?;
    l48 = l47;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_5280b134381d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l2, 16u32, 3419956651559382883i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l0, 6i64, ops::i64_extend_i32_u(s_i32_2), host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l6)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_dead7a6520d9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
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
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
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
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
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
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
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
    let mut l166: i64 = 0i64;
    let mut l167: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l16, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            break 'blk_1;
                        } else {
                            l3 = ops::i64_add(l3, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l17 = l0;
    l18 = 0i64;
    l19 = l3;
    'blk_6: {
        if ops::i64_le_u(l18, l19) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            s_i32_0 = ops::i64_le_u(l19, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l20 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l17, l18, l19, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_0 = l22;
        } else {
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
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    l29 = l28;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
        } else {
            s_i32_0 = l29;
        }
    }
    l30 = s_i32_0;
    'blk_9: {
        if ops::i64_gt_u(l3, 0i64) != 0 {
            l31 = l30;
            l32 = ops::i64_sub(l3, 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
            'blk_10: {
                if ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l33 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l31, l32, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store8(vm, 0, l35, 0u32, l33)?;
                    ops::i32_store(vm, 0, l35, 4u32, l34)?;
                    s_i32_0 = l35;
                } else {
                    l36 = 0i32;
                    l37 = 0i64;
                    l38 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l39 = s_i32_0;
                    ops::i64_store(vm, 0, l39, 0u32, l37)?;
                    ops::i64_store(vm, 0, l39, 8u32, l38)?;
                    l40 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store8(vm, 0, l41, 0u32, l36)?;
                    ops::i32_store(vm, 0, l41, 4u32, l40)?;
                    s_i32_0 = l41;
                }
            }
            l42 = 1i32;
            l43 = 58i64;
            l44 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l45 = s_i32_1;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l47 = s_i32_1;
            ops::i32_store8(vm, 0, l47, 0u32, l42)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l47, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l48 = 0i64;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(ops::i64_add(l48, 1i64), l2)) != 0 {
                        break 'blk_12;
                    }
                    l49 = l0;
                    l50 = l48;
                    s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                    'blk_14: {
                        if ops::i64_lt_u(l50, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l51 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l49, l50, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store8(vm, 0, l53, 0u32, l51)?;
                            ops::i32_store(vm, 0, l53, 4u32, l52)?;
                            s_i32_0 = l53;
                        } else {
                            l54 = 0i32;
                            l55 = 0i64;
                            l56 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l57 = s_i32_0;
                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                            l58 = l57;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store8(vm, 0, l59, 0u32, l54)?;
                            ops::i32_store(vm, 0, l59, 4u32, l58)?;
                            s_i32_0 = l59;
                        }
                    }
                    l60 = 1i32;
                    l61 = 125i64;
                    l62 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l63 = s_i32_1;
                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    l64 = l63;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store8(vm, 0, l65, 0u32, l60)?;
                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l65, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            l66 = l0;
                            l67 = ops::i64_add(l48, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
                            'blk_16: {
                                if ops::i64_lt_u(l67, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l68 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l66, l67, host)?;
                                    l69 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l70 = s_i32_0;
                                    ops::i32_store8(vm, 0, l70, 0u32, l68)?;
                                    ops::i32_store(vm, 0, l70, 4u32, l69)?;
                                    s_i32_0 = l70;
                                } else {
                                    l71 = 0i32;
                                    l72 = 0i64;
                                    l73 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                                    l75 = l74;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store8(vm, 0, l76, 0u32, l71)?;
                                    ops::i32_store(vm, 0, l76, 4u32, l75)?;
                                    s_i32_0 = l76;
                                }
                            }
                            l77 = 1i32;
                            l78 = 47i64;
                            l79 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l80 = s_i32_1;
                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                            l81 = l80;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l82 = s_i32_1;
                            ops::i32_store8(vm, 0, l82, 0u32, l77)?;
                            ops::i32_store(vm, 0, l82, 4u32, l81)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l82, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l83 = s_i32_0;
                    'blk_17: {
                        if l83 != 0 {
                            l84 = ops::i64_add(l48, 2i64);
                            l85 = l84;
                            'blk_18: {
                                'blk_19: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l85, l2)) != 0 {
                                        break 'blk_18;
                                    }
                                    l86 = l0;
                                    l87 = l85;
                                    s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                                    'blk_20: {
                                        if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l88 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l86, l87, host)?;
                                            l89 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l90 = s_i32_0;
                                            ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                            ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                            s_i32_0 = l90;
                                        } else {
                                            l91 = 0i32;
                                            l92 = 0i64;
                                            l93 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l94 = s_i32_0;
                                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                            l95 = l94;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l96 = s_i32_0;
                                            ops::i32_store8(vm, 0, l96, 0u32, l91)?;
                                            ops::i32_store(vm, 0, l96, 4u32, l95)?;
                                            s_i32_0 = l96;
                                        }
                                    }
                                    l97 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l97, 0u32)?;
                                    'blk_21: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            break 'blk_18;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l97, 4u32)?;
                                            l98 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l98, host)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l99 = 46i64;
                                                    l100 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l101 = s_i32_1;
                                                    ops::i64_store(vm, 0, l101, 0u32, l99)?;
                                                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l98, l101, host)?;
                                                    'blk_23: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l102 = 58i64;
                                                            l103 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l104 = s_i32_1;
                                                            ops::i64_store(vm, 0, l104, 0u32, l102)?;
                                                            ops::i64_store(vm, 0, l104, 8u32, l103)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l98, l104, host)?;
                                                        }
                                                    }
                                                }
                                            }
                                            'blk_24: {
                                                if s_i32_0 != 0 {
                                                    break 'blk_18;
                                                } else {
                                                }
                                            }
                                            l85 = ops::i64_add(l85, 1i64);
                                        }
                                    }
                                    continue 'blk_19;
                                    break 'blk_19;
                                }
                            }
                            'blk_25: {
                                if ops::i64_gt_u(l85, l84) != 0 {
                                    l105 = l0;
                                    l106 = l84;
                                    l107 = l85;
                                    'blk_26: {
                                        if ops::i64_le_u(l106, l107) != 0 {
                                            s_i32_1 = ops::i32_load(vm, 0, l105, 4u32)?;
                                            s_i32_0 = ops::i64_le_u(l107, ops::i64_extend_i32_u(s_i32_1));
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_27: {
                                        if s_i32_0 != 0 {
                                            l108 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l105, l106, l107, host)?;
                                            l109 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l110 = s_i32_0;
                                            ops::i32_store8(vm, 0, l110, 0u32, l108)?;
                                            ops::i32_store(vm, 0, l110, 4u32, l109)?;
                                            s_i32_0 = l110;
                                        } else {
                                            l111 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l112 = s_i32_0;
                                            ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                            ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                            l113 = l112;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l114 = s_i32_0;
                                            ops::i32_store8(vm, 0, l114, 0u32, l111)?;
                                            ops::i32_store(vm, 0, l114, 4u32, l113)?;
                                            s_i32_0 = l114;
                                        }
                                    }
                                    l115 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l116 = s_i32_0;
                                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                                    l117 = l116;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l115, 0u32)?;
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
                                        } else {
                                            s_i32_0 = l117;
                                        }
                                    }
                                    l118 = s_i32_0;
                                    l119 = l118;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t0 = l119;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l48 = ops::i64_add(l48, 1i64);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
        } else {
        }
    }
    l120 = l3;
    l121 = 0i64;
    'blk_29: {
        'blk_30: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l121, l3)) != 0 {
                break 'blk_29;
            }
            l122 = l30;
            l123 = l121;
            s_i32_1 = ops::i32_load(vm, 0, l122, 4u32)?;
            'blk_31: {
                if ops::i64_lt_u(l123, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l124 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l122, l123, host)?;
                    l125 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store8(vm, 0, l126, 0u32, l124)?;
                    ops::i32_store(vm, 0, l126, 4u32, l125)?;
                    s_i32_0 = l126;
                } else {
                    l127 = 0i32;
                    l128 = 0i64;
                    l129 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l130 = s_i32_0;
                    ops::i64_store(vm, 0, l130, 0u32, l128)?;
                    ops::i64_store(vm, 0, l130, 8u32, l129)?;
                    l131 = l130;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l132 = s_i32_0;
                    ops::i32_store8(vm, 0, l132, 0u32, l127)?;
                    ops::i32_store(vm, 0, l132, 4u32, l131)?;
                    s_i32_0 = l132;
                }
            }
            l133 = 1i32;
            l134 = 47i64;
            l135 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l136 = s_i32_1;
            ops::i64_store(vm, 0, l136, 0u32, l134)?;
            ops::i64_store(vm, 0, l136, 8u32, l135)?;
            l137 = l136;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l138 = s_i32_1;
            ops::i32_store8(vm, 0, l138, 0u32, l133)?;
            ops::i32_store(vm, 0, l138, 4u32, l137)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l138, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    l120 = l121;
                } else {
                }
            }
            l121 = ops::i64_add(l121, 1i64);
            continue 'blk_30;
            break 'blk_30;
        }
    }
    'blk_33: {
        if ops::i64_lt_u(l120, l3) != 0 {
            l139 = ops::i64_add(l120, 1i64);
            l140 = l3;
            'blk_34: {
                'blk_35: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_gt_u(l140, l139)) != 0 {
                        break 'blk_34;
                    }
                    l141 = l30;
                    l142 = ops::i64_sub(l140, 1i64);
                    s_i32_1 = ops::i32_load(vm, 0, l141, 4u32)?;
                    'blk_36: {
                        if ops::i64_lt_u(l142, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l143 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l141, l142, host)?;
                            l144 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l145 = s_i32_0;
                            ops::i32_store8(vm, 0, l145, 0u32, l143)?;
                            ops::i32_store(vm, 0, l145, 4u32, l144)?;
                            s_i32_0 = l145;
                        } else {
                            l146 = 0i32;
                            l147 = 0i64;
                            l148 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l149 = s_i32_0;
                            ops::i64_store(vm, 0, l149, 0u32, l147)?;
                            ops::i64_store(vm, 0, l149, 8u32, l148)?;
                            l150 = l149;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l151 = s_i32_0;
                            ops::i32_store8(vm, 0, l151, 0u32, l146)?;
                            ops::i32_store(vm, 0, l151, 4u32, l150)?;
                            s_i32_0 = l151;
                        }
                    }
                    l152 = s_i32_0;
                    l153 = 1i32;
                    l154 = 46i64;
                    l155 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l156 = s_i32_1;
                    ops::i64_store(vm, 0, l156, 0u32, l154)?;
                    ops::i64_store(vm, 0, l156, 8u32, l155)?;
                    l157 = l156;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l158 = s_i32_1;
                    ops::i32_store8(vm, 0, l158, 0u32, l153)?;
                    ops::i32_store(vm, 0, l158, 4u32, l157)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l152, l158, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l159 = 1i32;
                            l160 = 58i64;
                            l161 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l162 = s_i32_1;
                            ops::i64_store(vm, 0, l162, 0u32, l160)?;
                            ops::i64_store(vm, 0, l162, 8u32, l161)?;
                            l163 = l162;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l164 = s_i32_1;
                            ops::i32_store8(vm, 0, l164, 0u32, l159)?;
                            ops::i32_store(vm, 0, l164, 4u32, l163)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l152, l164, host)?;
                        }
                    }
                    'blk_38: {
                        if s_i32_0 != 0 {
                            l140 = ops::i64_sub(l140, 1i64);
                        } else {
                            break 'blk_34;
                        }
                    }
                    continue 'blk_35;
                    break 'blk_35;
                }
            }
            l165 = l30;
            l166 = l139;
            l167 = l140;
            'blk_39: {
                if ops::i64_le_u(l166, l167) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l165, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l167, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_40: {
                if s_i32_0 != 0 {
                    l168 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l165, l166, l167, host)?;
                    l169 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l170 = s_i32_0;
                    ops::i32_store8(vm, 0, l170, 0u32, l168)?;
                    ops::i32_store(vm, 0, l170, 4u32, l169)?;
                    s_i32_0 = l170;
                } else {
                    l171 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l172 = s_i32_0;
                    ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
                    ops::i32_store(vm, 0, l172, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
                    l173 = l172;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l174 = s_i32_0;
                    ops::i32_store8(vm, 0, l174, 0u32, l171)?;
                    ops::i32_store(vm, 0, l174, 4u32, l173)?;
                    s_i32_0 = l174;
                }
            }
            l175 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l176 = s_i32_0;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            l177 = l176;
            s_i32_0 = ops::i32_load8_u(vm, 0, l175, 0u32)?;
            'blk_41: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                } else {
                    s_i32_0 = l177;
                }
            }
            l178 = s_i32_0;
            l179 = l178;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t1 = l179;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t1);
        } else {
        }
    }
    l180 = l30;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t2 = l180;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t2);
    }

    #[inline(never)]
    pub fn f_dead7a6520d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_dead7a6520d9_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dca540378a67(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 98i32)?;
    ops::i32_store8(vm, 0, l2, 19u32, 32i32)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 32i32)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 47i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 116i32)?;
    ops::i32_store8(vm, 0, l8, 21u32, 32i32)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l10, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l10, 20u32, 99i32)?;
    ops::i32_store8(vm, 0, l10, 21u32, 116i32)?;
    ops::i32_store8(vm, 0, l10, 22u32, 32i32)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l12, 19u32, 97i32)?;
    ops::i32_store8(vm, 0, l12, 20u32, 115i32)?;
    ops::i32_store8(vm, 0, l12, 21u32, 32i32)?;
    l13 = l12;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l14, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l14, 19u32, 110i32)?;
    ops::i32_store8(vm, 0, l14, 20u32, 100i32)?;
    ops::i32_store8(vm, 0, l14, 21u32, 32i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l16, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l16, 17u32, 112i32)?;
    ops::i32_store8(vm, 0, l16, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l16, 19u32, 113i32)?;
    ops::i32_store8(vm, 0, l16, 20u32, 117i32)?;
    ops::i32_store8(vm, 0, l16, 21u32, 101i32)?;
    ops::i32_store8(vm, 0, l16, 22u32, 32i32)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l18, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l18, 17u32, 121i32)?;
    ops::i32_store8(vm, 0, l18, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l18, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l18, 20u32, 32i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l20, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l20, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l20, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l20, 19u32, 109i32)?;
    ops::i32_store8(vm, 0, l20, 20u32, 32i32)?;
    l21 = l20;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l22, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l22, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l22, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l22, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l22, 20u32, 115i32)?;
    ops::i32_store8(vm, 0, l22, 21u32, 32i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 15i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 15i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l24, 16u32, 8386654075301880417i64)?;
    ops::i32_store8(vm, 0, l24, 24u32, 32i32)?;
    ops::i32_store8(vm, 0, l24, 25u32, 99i32)?;
    ops::i32_store8(vm, 0, l24, 26u32, 108i32)?;
    ops::i32_store8(vm, 0, l24, 27u32, 97i32)?;
    ops::i32_store8(vm, 0, l24, 28u32, 115i32)?;
    ops::i32_store8(vm, 0, l24, 29u32, 115i32)?;
    ops::i32_store8(vm, 0, l24, 30u32, 32i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l26, 16u32, 7161117524010233449i64)?;
    ops::i32_store8(vm, 0, l26, 24u32, 101i32)?;
    ops::i32_store8(vm, 0, l26, 25u32, 32i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l28 = s_i32_0;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l28, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l28, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l28, 18u32, 99i32)?;
    ops::i32_store8(vm, 0, l28, 19u32, 114i32)?;
    ops::i32_store8(vm, 0, l28, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l28, 21u32, 32i32)?;
    l29 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l30, 16u32, 2338038279173141095i64)?;
    vm.deduct_1(host)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l32, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l32, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l32, 18u32, 107i32)?;
    ops::i32_store8(vm, 0, l32, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l32, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l32, 21u32, 32i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l34, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l34, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l34, 18u32, 108i32)?;
    ops::i32_store8(vm, 0, l34, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l34, 20u32, 32i32)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l36, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l36, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l36, 18u32, 103i32)?;
    ops::i32_store8(vm, 0, l36, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l36, 20u32, 120i32)?;
    ops::i32_store8(vm, 0, l36, 21u32, 32i32)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l38, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l38, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l38, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l38, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l38, 20u32, 114i32)?;
    ops::i32_store8(vm, 0, l38, 21u32, 116i32)?;
    ops::i32_store8(vm, 0, l38, 22u32, 32i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 92i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 19i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 19i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l40, 16u32, l3)?;
    ops::i32_store(vm, 0, l40, 20u32, l5)?;
    ops::i32_store(vm, 0, l40, 24u32, l7)?;
    ops::i32_store(vm, 0, l40, 28u32, l9)?;
    ops::i32_store(vm, 0, l40, 32u32, l11)?;
    ops::i32_store(vm, 0, l40, 36u32, l13)?;
    ops::i32_store(vm, 0, l40, 40u32, l15)?;
    ops::i32_store(vm, 0, l40, 44u32, l17)?;
    ops::i32_store(vm, 0, l40, 48u32, l19)?;
    ops::i32_store(vm, 0, l40, 52u32, l21)?;
    ops::i32_store(vm, 0, l40, 56u32, l23)?;
    ops::i32_store(vm, 0, l40, 60u32, l25)?;
    ops::i32_store(vm, 0, l40, 64u32, l27)?;
    ops::i32_store(vm, 0, l40, 68u32, l29)?;
    ops::i32_store(vm, 0, l40, 72u32, l31)?;
    ops::i32_store(vm, 0, l40, 76u32, l33)?;
    ops::i32_store(vm, 0, l40, 80u32, l35)?;
    ops::i32_store(vm, 0, l40, 84u32, l37)?;
    ops::i32_store(vm, 0, l40, 88u32, l39)?;
    l41 = l40;
    l42 = l41;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    l44 = s_i32_0;
    l45 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l45, l44) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l43, ops::i32_mul(l45, 4i32)), 0u32)?;
            l46 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l0, l46, 1i32, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l47 = 1i32;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l47);
                    } else {
                    }
                }
            }
            l45 = ops::i32_add(l45, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l48 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l48);
    }

    #[inline(never)]
    pub fn f_8a481d2cb690_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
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
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    'blk_1: {
        if l4 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = l0;
    l8 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
    'blk_3: {
        if ops::i64_lt_u(l8, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        } else {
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
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = l17;
        } else {
            l18 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
        }
    }
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    'blk_5: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l20 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
        } else {
        }
    }
    l21 = l19;
    l22 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l21, 4u32)?;
    'blk_6: {
        if ops::i64_lt_u(l22, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l23 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l21, l22, host)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l25 = s_i32_0;
            ops::i32_store8(vm, 0, l25, 0u32, l23)?;
            ops::i32_store(vm, 0, l25, 4u32, l24)?;
            s_i32_0 = l25;
        } else {
            l26 = 0i32;
            l27 = 0i64;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l26)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l34 = s_i32_0;
            l35 = 32i64;
            l36 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l37 = s_i32_1;
            ops::i64_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l34, l37, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l38 = 9i64;
                    l39 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_1;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l34, l40, host)?;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l41 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l41));
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l19, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
    'blk_10: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l43 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
    l44 = s_i32_1;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l44, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l44, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l44, 18u32, 32i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l44, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l45 = s_i32_1;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l45, 16u32, 117i32)?;
            ops::i32_store8(vm, 0, l45, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l45, 18u32, 101i32)?;
            ops::i32_store8(vm, 0, l45, 19u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l45, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 18i32, host)?;
                    l46 = s_i32_1;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 2i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l46, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l46, 16u32, 58i32)?;
                    ops::i32_store8(vm, 0, l46, 17u32, 58i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l46, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                            l47 = s_i32_1;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l47, 16u32, 125i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l47, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 17i32, host)?;
                                    l48 = s_i32_1;
                                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                    ops::i32_store(vm, 0, l48, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l48, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l48, 16u32, 41i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l42, l48, host)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            l49 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l49));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, s_i32_1, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l50 = l42;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            let __t0 = l50;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
        } else {
        }
    }
    l51 = 1i32;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
    }

    #[inline(never)]
    pub fn f_8a481d2cb690(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8a481d2cb690_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5c27165b61c3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            l3 = ops::i64_sub(l3, 1i64);
            l4 = l0;
            l5 = l3;
            s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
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
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    l12 = l11;
                    l13 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, l10)?;
                    ops::i32_store(vm, 0, l18, 4u32, l12)?;
                    ops::i32_store(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l9)?;
                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l22 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l22);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                    l23 = s_i32_0;
                    l24 = l23;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 3i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                            l25 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 0u32)?;
                            'blk_6: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l26 = 0i32;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l26);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l27 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                            'blk_7: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                                    l28 = s_i32_1;
                                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                                    ops::i32_store(vm, 0, l28, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l28, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l28, 16u32, 64i32)?;
                                    ops::i32_store8(vm, 0, l28, 17u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l28, 18u32, 99i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l27, l28, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l29 = 1i32;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(l29);
                                } else {
                                }
                            }
                        } else {
                            l30 = 0i32;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l30);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l31 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_dcd785fc03af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l4)) != 0 {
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
                    l12 = 0i64;
                    l13 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            l5 = ops::i64_add(l5, 1i64);
            l18 = 1i32;
            l19 = l2;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l20 = s_i32_1;
            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
            ops::i32_store(vm, 0, l20, 4u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l20, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l21 = l5;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l21);
                } else {
                }
            }
            l22 = 34i64;
            l23 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_1;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, l24, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l25 = 1i32;
                    l26 = 47i64;
                    l27 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_1;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store8(vm, 0, l30, 0u32, l25)?;
                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l30, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l31 = 1i32;
                            l32 = 92i64;
                            l33 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l34 = s_i32_1;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l36 = s_i32_1;
                            ops::i32_store8(vm, 0, l36, 0u32, l31)?;
                            ops::i32_store(vm, 0, l36, 4u32, l35)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l36, host)?;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l37 = l5;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_541ae68ec04a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l2 = 46i64;
            l3 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_1;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l5 = 59i64;
                    l6 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l7 = s_i32_1;
                    ops::i64_store(vm, 0, l7, 0u32, l5)?;
                    ops::i64_store(vm, 0, l7, 8u32, l6)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l7, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l8 = 123i64;
                            l9 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l10 = s_i32_1;
                            ops::i64_store(vm, 0, l10, 0u32, l8)?;
                            ops::i64_store(vm, 0, l10, 8u32, l9)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l10, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l11 = 125i64;
                                    l12 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l13 = s_i32_1;
                                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l14 = 40i64;
                                            l15 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l16 = s_i32_1;
                                            ops::i64_store(vm, 0, l16, 0u32, l14)?;
                                            ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l16, host)?;
                                            'blk_6: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l17 = 41i64;
                                                    l18 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l19 = s_i32_1;
                                                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                                                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l19, host)?;
                                                    'blk_7: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l20 = 44i64;
                                                            l21 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l22 = s_i32_1;
                                                            ops::i64_store(vm, 0, l22, 0u32, l20)?;
                                                            ops::i64_store(vm, 0, l22, 8u32, l21)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l22, host)?;
                                                            'blk_8: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l23 = 34i64;
                                                                    l24 = 0i64;
                                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l25 = s_i32_1;
                                                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l25, host)?;
                                                                    'blk_9: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l26 = 39i64;
                                                                            l27 = 0i64;
                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                            l28 = s_i32_1;
                                                                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                                                                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l28, host)?;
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
    l29 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l29);
    }

}
