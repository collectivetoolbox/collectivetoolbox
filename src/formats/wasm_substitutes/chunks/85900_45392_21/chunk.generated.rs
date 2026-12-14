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

//! Generated native Rust WebAssembly substitute chunk `85900_45392_21`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_ee85ae3113af(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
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
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i64 = 0i64;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i64 = 0i64;
    let mut l233: i64 = 0i64;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i64 = 0i64;
    let mut l245: i64 = 0i64;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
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
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i64 = 0i64;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i64 = 0i64;
    let mut l284: i64 = 0i64;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i64 = 0i64;
    let mut l293: i64 = 0i64;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i64 = 0i64;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i64 = 0i64;
    let mut l305: i64 = 0i64;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i64 = 0i64;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i64 = 0i64;
    let mut l317: i64 = 0i64;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i64 = 0i64;
    let mut l321: i64 = 0i64;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i64 = 0i64;
    let mut l325: i64 = 0i64;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i64 = 0i64;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i64 = 0i64;
    let mut l341: i64 = 0i64;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i64 = 0i64;
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i64 = 0i64;
    let mut l356: i64 = 0i64;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i64 = 0i64;
    let mut l360: i64 = 0i64;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i64 = 0i64;
    let mut l368: i64 = 0i64;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i64 = 0i64;
    let mut l383: i64 = 0i64;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i64 = 0i64;
    let mut l387: i64 = 0i64;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i64 = 0i64;
    let mut l395: i64 = 0i64;
    let mut l396: i32 = 0i32;
    let mut l397: i32 = 0i32;
    let mut l398: i64 = 0i64;
    let mut l399: i64 = 0i64;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i64 = 0i64;
    let mut l403: i64 = 0i64;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i64 = 0i64;
    let mut l407: i64 = 0i64;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i64 = 0i64;
    let mut l411: i64 = 0i64;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i64 = 0i64;
    let mut l415: i64 = 0i64;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i64 = 0i64;
    let mut l419: i64 = 0i64;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i64 = 0i64;
    let mut l423: i64 = 0i64;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i64 = 0i64;
    let mut l427: i64 = 0i64;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i64 = 0i64;
    let mut l431: i64 = 0i64;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i64 = 0i64;
    let mut l435: i64 = 0i64;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i64 = 0i64;
    let mut l439: i64 = 0i64;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i64 = 0i64;
    let mut l443: i64 = 0i64;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i64 = 0i64;
    let mut l447: i64 = 0i64;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i64 = 0i64;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i64 = 0i64;
    let mut l458: i64 = 0i64;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
    let mut l462: i64 = 0i64;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i64 = 0i64;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i64 = 0i64;
    let mut l473: i64 = 0i64;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i64 = 0i64;
    let mut l477: i64 = 0i64;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i64 = 0i64;
    let mut l481: i64 = 0i64;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i64 = 0i64;
    let mut l485: i64 = 0i64;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i64 = 0i64;
    let mut l489: i64 = 0i64;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i64 = 0i64;
    let mut l493: i64 = 0i64;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i64 = 0i64;
    let mut l497: i64 = 0i64;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i64 = 0i64;
    let mut l501: i64 = 0i64;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i64 = 0i64;
    let mut l505: i64 = 0i64;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i64 = 0i64;
    let mut l509: i64 = 0i64;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i64 = 0i64;
    let mut l516: i64 = 0i64;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i64 = 0i64;
    let mut l520: i64 = 0i64;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i64 = 0i64;
    let mut l524: i64 = 0i64;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i64 = 0i64;
    let mut l528: i64 = 0i64;
    let mut l529: i32 = 0i32;
    let mut l530: i32 = 0i32;
    let mut l531: i64 = 0i64;
    let mut l532: i64 = 0i64;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i64 = 0i64;
    let mut l536: i64 = 0i64;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i64 = 0i64;
    let mut l540: i64 = 0i64;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i64 = 0i64;
    let mut l544: i64 = 0i64;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i64 = 0i64;
    let mut l548: i64 = 0i64;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i64 = 0i64;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i64 = 0i64;
    let mut l556: i64 = 0i64;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i64 = 0i64;
    let mut l560: i64 = 0i64;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_1;
            }
            l7 = l1;
            l8 = l6;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                    s_i32_0 = l18;
                }
            }
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            'blk_5: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l2, l6, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l19, host)?;
                    l21 = s_i64_0;
                    'blk_7: {
                        if ops::i64_eq(l21, 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
                            l22 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    l23 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_i32_i64_ret_i64(vm, c_map, 8usize, l1, l2, l6, host)?;
                                    l24 = s_i64_0;
                                    l25 = ops::i64_add(ops::i64_sub(l24, l6), 1i64);
                                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                    'blk_9: {
                                        if ops::i64_gt_u(l25, s_i64_1) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l23, host)?;
                                            l26 = s_i32_0;
                                            l27 = l0;
                                            l28 = ops::i64_add(l6, 1i64);
                                            l29 = 114i64;
                                            l30 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l31 = s_i32_1;
                                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                                            l32 = l31;
                                            l33 = 111i64;
                                            l34 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l35 = s_i32_1;
                                            ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                            ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                            l36 = l35;
                                            l37 = 117i64;
                                            l38 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l39 = s_i32_1;
                                            ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                            ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                            l40 = l39;
                                            l41 = 116i64;
                                            l42 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l43 = s_i32_1;
                                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                            l44 = l43;
                                            l45 = 105i64;
                                            l46 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l47 = s_i32_1;
                                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                            l48 = l47;
                                            l49 = 110i64;
                                            l50 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l51 = s_i32_1;
                                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                            l52 = l51;
                                            l53 = 101i64;
                                            l54 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l55 = s_i32_1;
                                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                            l56 = l55;
                                            l57 = 32i64;
                                            l58 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l59 = s_i32_1;
                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                            l60 = l59;
                                            l61 = 96i64;
                                            l62 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l63 = s_i32_1;
                                            ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                            l64 = l63;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
                                            l65 = s_i32_1;
                                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                                            ops::i32_store(vm, 0, l65, 4u32, 9i32)?;
                                            ops::i32_store(vm, 0, l65, 8u32, 9i32)?;
                                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l65, 16u32, l32)?;
                                            ops::i32_store(vm, 0, l65, 20u32, l36)?;
                                            ops::i32_store(vm, 0, l65, 24u32, l40)?;
                                            ops::i32_store(vm, 0, l65, 28u32, l44)?;
                                            ops::i32_store(vm, 0, l65, 32u32, l48)?;
                                            ops::i32_store(vm, 0, l65, 36u32, l52)?;
                                            ops::i32_store(vm, 0, l65, 40u32, l56)?;
                                            ops::i32_store(vm, 0, l65, 44u32, l60)?;
                                            ops::i32_store(vm, 0, l65, 48u32, l64)?;
                                            l66 = l65;
                                            l67 = l26;
                                            l68 = 96i64;
                                            l69 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l70 = s_i32_1;
                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                            l71 = l70;
                                            l72 = 32i64;
                                            l73 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l74 = s_i32_1;
                                            ops::i64_store(vm, 0, l74, 0u32, l72)?;
                                            ops::i64_store(vm, 0, l74, 8u32, l73)?;
                                            l75 = l74;
                                            l76 = 105i64;
                                            l77 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l78 = s_i32_1;
                                            ops::i64_store(vm, 0, l78, 0u32, l76)?;
                                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                                            l79 = l78;
                                            l80 = 115i64;
                                            l81 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l82 = s_i32_1;
                                            ops::i64_store(vm, 0, l82, 0u32, l80)?;
                                            ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                            l83 = l82;
                                            l84 = 32i64;
                                            l85 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l86 = s_i32_1;
                                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                                            l87 = l86;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                            l88 = s_i32_1;
                                            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                                            ops::i32_store(vm, 0, l88, 4u32, 5i32)?;
                                            ops::i32_store(vm, 0, l88, 8u32, 5i32)?;
                                            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l88, 16u32, l71)?;
                                            ops::i32_store(vm, 0, l88, 20u32, l75)?;
                                            ops::i32_store(vm, 0, l88, 24u32, l79)?;
                                            ops::i32_store(vm, 0, l88, 28u32, l83)?;
                                            ops::i32_store(vm, 0, l88, 32u32, l87)?;
                                            l89 = l88;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l25, host)?;
                                            l90 = s_i32_1;
                                            l91 = 32i64;
                                            l92 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l93 = s_i32_1;
                                            ops::i64_store(vm, 0, l93, 0u32, l91)?;
                                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                                            l94 = l93;
                                            l95 = 108i64;
                                            l96 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l97 = s_i32_1;
                                            ops::i64_store(vm, 0, l97, 0u32, l95)?;
                                            ops::i64_store(vm, 0, l97, 8u32, l96)?;
                                            l98 = l97;
                                            l99 = 105i64;
                                            l100 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l101 = s_i32_1;
                                            ops::i64_store(vm, 0, l101, 0u32, l99)?;
                                            ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                            l102 = l101;
                                            l103 = 110i64;
                                            l104 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l105 = s_i32_1;
                                            ops::i64_store(vm, 0, l105, 0u32, l103)?;
                                            ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                            l106 = l105;
                                            l107 = 101i64;
                                            l108 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l109 = s_i32_1;
                                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                                            l110 = l109;
                                            l111 = 115i64;
                                            l112 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l113 = s_i32_1;
                                            ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                            ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                            l114 = l113;
                                            l115 = 32i64;
                                            vm.deduct_1(host)?;
                                            l116 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l117 = s_i32_1;
                                            ops::i64_store(vm, 0, l117, 0u32, l115)?;
                                            ops::i64_store(vm, 0, l117, 8u32, l116)?;
                                            l118 = l117;
                                            l119 = 108i64;
                                            l120 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l121 = s_i32_1;
                                            ops::i64_store(vm, 0, l121, 0u32, l119)?;
                                            ops::i64_store(vm, 0, l121, 8u32, l120)?;
                                            l122 = l121;
                                            l123 = 111i64;
                                            l124 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l125 = s_i32_1;
                                            ops::i64_store(vm, 0, l125, 0u32, l123)?;
                                            ops::i64_store(vm, 0, l125, 8u32, l124)?;
                                            l126 = l125;
                                            l127 = 110i64;
                                            l128 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l129 = s_i32_1;
                                            ops::i64_store(vm, 0, l129, 0u32, l127)?;
                                            ops::i64_store(vm, 0, l129, 8u32, l128)?;
                                            l130 = l129;
                                            l131 = 103i64;
                                            l132 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l133 = s_i32_1;
                                            ops::i64_store(vm, 0, l133, 0u32, l131)?;
                                            ops::i64_store(vm, 0, l133, 8u32, l132)?;
                                            l134 = l133;
                                            l135 = 32i64;
                                            l136 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l137 = s_i32_1;
                                            ops::i64_store(vm, 0, l137, 0u32, l135)?;
                                            ops::i64_store(vm, 0, l137, 8u32, l136)?;
                                            l138 = l137;
                                            l139 = 40i64;
                                            l140 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l141 = s_i32_1;
                                            ops::i64_store(vm, 0, l141, 0u32, l139)?;
                                            ops::i64_store(vm, 0, l141, 8u32, l140)?;
                                            l142 = l141;
                                            l143 = 108i64;
                                            l144 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l145 = s_i32_1;
                                            ops::i64_store(vm, 0, l145, 0u32, l143)?;
                                            ops::i64_store(vm, 0, l145, 8u32, l144)?;
                                            l146 = l145;
                                            l147 = 105i64;
                                            l148 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l149 = s_i32_1;
                                            ops::i64_store(vm, 0, l149, 0u32, l147)?;
                                            ops::i64_store(vm, 0, l149, 8u32, l148)?;
                                            l150 = l149;
                                            l151 = 110i64;
                                            l152 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l153 = s_i32_1;
                                            ops::i64_store(vm, 0, l153, 0u32, l151)?;
                                            ops::i64_store(vm, 0, l153, 8u32, l152)?;
                                            l154 = l153;
                                            l155 = 101i64;
                                            l156 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l157 = s_i32_1;
                                            ops::i64_store(vm, 0, l157, 0u32, l155)?;
                                            ops::i64_store(vm, 0, l157, 8u32, l156)?;
                                            l158 = l157;
                                            l159 = 115i64;
                                            l160 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l161 = s_i32_1;
                                            ops::i64_store(vm, 0, l161, 0u32, l159)?;
                                            ops::i64_store(vm, 0, l161, 8u32, l160)?;
                                            l162 = l161;
                                            l163 = 32i64;
                                            l164 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l165 = s_i32_1;
                                            ops::i64_store(vm, 0, l165, 0u32, l163)?;
                                            ops::i64_store(vm, 0, l165, 8u32, l164)?;
                                            l166 = l165;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 92i32, host)?;
                                            l167 = s_i32_1;
                                            ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                            ops::i32_store(vm, 0, l167, 4u32, 19i32)?;
                                            ops::i32_store(vm, 0, l167, 8u32, 19i32)?;
                                            ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l167, 16u32, l94)?;
                                            ops::i32_store(vm, 0, l167, 20u32, l98)?;
                                            ops::i32_store(vm, 0, l167, 24u32, l102)?;
                                            ops::i32_store(vm, 0, l167, 28u32, l106)?;
                                            ops::i32_store(vm, 0, l167, 32u32, l110)?;
                                            ops::i32_store(vm, 0, l167, 36u32, l114)?;
                                            ops::i32_store(vm, 0, l167, 40u32, l118)?;
                                            ops::i32_store(vm, 0, l167, 44u32, l122)?;
                                            ops::i32_store(vm, 0, l167, 48u32, l126)?;
                                            ops::i32_store(vm, 0, l167, 52u32, l130)?;
                                            ops::i32_store(vm, 0, l167, 56u32, l134)?;
                                            ops::i32_store(vm, 0, l167, 60u32, l138)?;
                                            ops::i32_store(vm, 0, l167, 64u32, l142)?;
                                            ops::i32_store(vm, 0, l167, 68u32, l146)?;
                                            ops::i32_store(vm, 0, l167, 72u32, l150)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l167, 76u32, l154)?;
                                            ops::i32_store(vm, 0, l167, 80u32, l158)?;
                                            ops::i32_store(vm, 0, l167, 84u32, l162)?;
                                            ops::i32_store(vm, 0, l167, 88u32, l166)?;
                                            l168 = l167;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(l6, 1i64), host)?;
                                            l169 = s_i32_1;
                                            l170 = 46i64;
                                            l171 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l172 = s_i32_1;
                                            ops::i64_store(vm, 0, l172, 0u32, l170)?;
                                            ops::i64_store(vm, 0, l172, 8u32, l171)?;
                                            l173 = l172;
                                            l174 = 46i64;
                                            l175 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l176 = s_i32_1;
                                            ops::i64_store(vm, 0, l176, 0u32, l174)?;
                                            ops::i64_store(vm, 0, l176, 8u32, l175)?;
                                            l177 = l176;
                                            l178 = 61i64;
                                            l179 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l180 = s_i32_1;
                                            ops::i64_store(vm, 0, l180, 0u32, l178)?;
                                            ops::i64_store(vm, 0, l180, 8u32, l179)?;
                                            l181 = l180;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                            l182 = s_i32_1;
                                            ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                                            ops::i32_store(vm, 0, l182, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l182, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l182, 16u32, l173)?;
                                            ops::i32_store(vm, 0, l182, 20u32, l177)?;
                                            ops::i32_store(vm, 0, l182, 24u32, l181)?;
                                            l183 = l182;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(l24, 1i64), host)?;
                                            l184 = s_i32_1;
                                            l185 = 59i64;
                                            l186 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l187 = s_i32_1;
                                            ops::i64_store(vm, 0, l187, 0u32, l185)?;
                                            ops::i64_store(vm, 0, l187, 8u32, l186)?;
                                            l188 = l187;
                                            l189 = 32i64;
                                            l190 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l191 = s_i32_1;
                                            ops::i64_store(vm, 0, l191, 0u32, l189)?;
                                            ops::i64_store(vm, 0, l191, 8u32, l190)?;
                                            l192 = l191;
                                            l193 = 101i64;
                                            l194 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l195 = s_i32_1;
                                            ops::i64_store(vm, 0, l195, 0u32, l193)?;
                                            ops::i64_store(vm, 0, l195, 8u32, l194)?;
                                            l196 = l195;
                                            l197 = 120i64;
                                            l198 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l199 = s_i32_1;
                                            ops::i64_store(vm, 0, l199, 0u32, l197)?;
                                            ops::i64_store(vm, 0, l199, 8u32, l198)?;
                                            l200 = l199;
                                            l201 = 99i64;
                                            l202 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l203 = s_i32_1;
                                            ops::i64_store(vm, 0, l203, 0u32, l201)?;
                                            ops::i64_store(vm, 0, l203, 8u32, l202)?;
                                            l204 = l203;
                                            l205 = 101i64;
                                            l206 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l207 = s_i32_1;
                                            ops::i64_store(vm, 0, l207, 0u32, l205)?;
                                            ops::i64_store(vm, 0, l207, 8u32, l206)?;
                                            l208 = l207;
                                            l209 = 101i64;
                                            l210 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l211 = s_i32_1;
                                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                                            l212 = l211;
                                            l213 = 100i64;
                                            l214 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l215 = s_i32_1;
                                            ops::i64_store(vm, 0, l215, 0u32, l213)?;
                                            ops::i64_store(vm, 0, l215, 8u32, l214)?;
                                            l216 = l215;
                                            l217 = 115i64;
                                            l218 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l219 = s_i32_1;
                                            ops::i64_store(vm, 0, l219, 0u32, l217)?;
                                            ops::i64_store(vm, 0, l219, 8u32, l218)?;
                                            l220 = l219;
                                            l221 = 32i64;
                                            l222 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l223 = s_i32_1;
                                            ops::i64_store(vm, 0, l223, 0u32, l221)?;
                                            ops::i64_store(vm, 0, l223, 8u32, l222)?;
                                            l224 = l223;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
                                            l225 = s_i32_1;
                                            ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l225, 4u32, 10i32)?;
                                            ops::i32_store(vm, 0, l225, 8u32, 10i32)?;
                                            ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l225, 16u32, l188)?;
                                            ops::i32_store(vm, 0, l225, 20u32, l192)?;
                                            ops::i32_store(vm, 0, l225, 24u32, l196)?;
                                            ops::i32_store(vm, 0, l225, 28u32, l200)?;
                                            ops::i32_store(vm, 0, l225, 32u32, l204)?;
                                            ops::i32_store(vm, 0, l225, 36u32, l208)?;
                                            ops::i32_store(vm, 0, l225, 40u32, l212)?;
                                            ops::i32_store(vm, 0, l225, 44u32, l216)?;
                                            ops::i32_store(vm, 0, l225, 48u32, l220)?;
                                            ops::i32_store(vm, 0, l225, 52u32, l224)?;
                                            l226 = l225;
                                            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                                            l227 = s_i32_1;
                                            l228 = 45i64;
                                            l229 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l230 = s_i32_1;
                                            ops::i64_store(vm, 0, l230, 0u32, l228)?;
                                            ops::i64_store(vm, 0, l230, 8u32, l229)?;
                                            l231 = l230;
                                            l232 = 108i64;
                                            l233 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l234 = s_i32_1;
                                            ops::i64_store(vm, 0, l234, 0u32, l232)?;
                                            ops::i64_store(vm, 0, l234, 8u32, l233)?;
                                            l235 = l234;
                                            l236 = 105i64;
                                            l237 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l238 = s_i32_1;
                                            ops::i64_store(vm, 0, l238, 0u32, l236)?;
                                            ops::i64_store(vm, 0, l238, 8u32, l237)?;
                                            l239 = l238;
                                            l240 = 110i64;
                                            l241 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l242 = s_i32_1;
                                            ops::i64_store(vm, 0, l242, 0u32, l240)?;
                                            ops::i64_store(vm, 0, l242, 8u32, l241)?;
                                            l243 = l242;
                                            l244 = 101i64;
                                            l245 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l246 = s_i32_1;
                                            ops::i64_store(vm, 0, l246, 0u32, l244)?;
                                            ops::i64_store(vm, 0, l246, 8u32, l245)?;
                                            l247 = l246;
                                            l248 = 32i64;
                                            l249 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l250 = s_i32_1;
                                            ops::i64_store(vm, 0, l250, 0u32, l248)?;
                                            ops::i64_store(vm, 0, l250, 8u32, l249)?;
                                            l251 = l250;
                                            l252 = 108i64;
                                            l253 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l254 = s_i32_1;
                                            ops::i64_store(vm, 0, l254, 0u32, l252)?;
                                            ops::i64_store(vm, 0, l254, 8u32, l253)?;
                                            l255 = l254;
                                            l256 = 105i64;
                                            l257 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l258 = s_i32_1;
                                            ops::i64_store(vm, 0, l258, 0u32, l256)?;
                                            ops::i64_store(vm, 0, l258, 8u32, l257)?;
                                            l259 = l258;
                                            l260 = 109i64;
                                            l261 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l262 = s_i32_1;
                                            ops::i64_store(vm, 0, l262, 0u32, l260)?;
                                            ops::i64_store(vm, 0, l262, 8u32, l261)?;
                                            l263 = l262;
                                            l264 = 105i64;
                                            l265 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l266 = s_i32_1;
                                            ops::i64_store(vm, 0, l266, 0u32, l264)?;
                                            ops::i64_store(vm, 0, l266, 8u32, l265)?;
                                            l267 = l266;
                                            l268 = 116i64;
                                            l269 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l270 = s_i32_1;
                                            ops::i64_store(vm, 0, l270, 0u32, l268)?;
                                            ops::i64_store(vm, 0, l270, 8u32, l269)?;
                                            l271 = l270;
                                            l272 = 41i64;
                                            l273 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l274 = s_i32_1;
                                            ops::i64_store(vm, 0, l274, 0u32, l272)?;
                                            ops::i64_store(vm, 0, l274, 8u32, l273)?;
                                            l275 = l274;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 64i32, host)?;
                                            l276 = s_i32_1;
                                            ops::i32_store(vm, 0, l276, 0u32, ops::i32_add(l276, 16i32))?;
                                            ops::i32_store(vm, 0, l276, 4u32, 12i32)?;
                                            ops::i32_store(vm, 0, l276, 8u32, 12i32)?;
                                            ops::i32_store(vm, 0, l276, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l276, 16u32, l231)?;
                                            ops::i32_store(vm, 0, l276, 20u32, l235)?;
                                            ops::i32_store(vm, 0, l276, 24u32, l239)?;
                                            ops::i32_store(vm, 0, l276, 28u32, l243)?;
                                            ops::i32_store(vm, 0, l276, 32u32, l247)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l276, 36u32, l251)?;
                                            ops::i32_store(vm, 0, l276, 40u32, l255)?;
                                            ops::i32_store(vm, 0, l276, 44u32, l259)?;
                                            ops::i32_store(vm, 0, l276, 48u32, l263)?;
                                            ops::i32_store(vm, 0, l276, 52u32, l267)?;
                                            ops::i32_store(vm, 0, l276, 56u32, l271)?;
                                            ops::i32_store(vm, 0, l276, 60u32, l275)?;
                                            l277 = l276;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 60i32, host)?;
                                            l278 = s_i32_1;
                                            ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
                                            ops::i32_store(vm, 0, l278, 4u32, 11i32)?;
                                            ops::i32_store(vm, 0, l278, 8u32, 11i32)?;
                                            ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l278, 16u32, l66)?;
                                            ops::i32_store(vm, 0, l278, 20u32, l67)?;
                                            ops::i32_store(vm, 0, l278, 24u32, l89)?;
                                            ops::i32_store(vm, 0, l278, 28u32, l90)?;
                                            ops::i32_store(vm, 0, l278, 32u32, l168)?;
                                            ops::i32_store(vm, 0, l278, 36u32, l169)?;
                                            ops::i32_store(vm, 0, l278, 40u32, l183)?;
                                            ops::i32_store(vm, 0, l278, 44u32, l184)?;
                                            ops::i32_store(vm, 0, l278, 48u32, l226)?;
                                            ops::i32_store(vm, 0, l278, 52u32, l227)?;
                                            ops::i32_store(vm, 0, l278, 56u32, l277)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l278, host)?;
                                            l279 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                            l280 = s_i32_1;
                                            ops::i32_store(vm, 0, l280, 0u32, l27)?;
                                            ops::i64_store(vm, 0, l280, 8u32, l28)?;
                                            ops::i32_store(vm, 0, l280, 16u32, l279)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l280, host)?;
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l20, host)?;
                            l281 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l281, 0u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l281, 4u32)?;
                                    l282 = s_i32_0;
                                    s_i64_0 = dispatch.call_p_i32_i32_i64_i64_ret_i64(vm, c_map, 14usize, l1, l2, l6, l21, host)?;
                                    l283 = s_i64_0;
                                    l284 = ops::i64_add(ops::i64_sub(l283, l6), 1i64);
                                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                    'blk_11: {
                                        if ops::i64_gt_u(l284, s_i64_1) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l282, host)?;
                                            l285 = s_i32_0;
                                            l286 = l0;
                                            l287 = ops::i64_add(l6, 1i64);
                                            l288 = 110i64;
                                            l289 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l290 = s_i32_1;
                                            ops::i64_store(vm, 0, l290, 0u32, l288)?;
                                            ops::i64_store(vm, 0, l290, 8u32, l289)?;
                                            l291 = l290;
                                            l292 = 101i64;
                                            l293 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l294 = s_i32_1;
                                            ops::i64_store(vm, 0, l294, 0u32, l292)?;
                                            ops::i64_store(vm, 0, l294, 8u32, l293)?;
                                            l295 = l294;
                                            l296 = 115i64;
                                            l297 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l298 = s_i32_1;
                                            ops::i64_store(vm, 0, l298, 0u32, l296)?;
                                            ops::i64_store(vm, 0, l298, 8u32, l297)?;
                                            l299 = l298;
                                            l300 = 116i64;
                                            l301 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l302 = s_i32_1;
                                            ops::i64_store(vm, 0, l302, 0u32, l300)?;
                                            ops::i64_store(vm, 0, l302, 8u32, l301)?;
                                            l303 = l302;
                                            l304 = 101i64;
                                            l305 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l306 = s_i32_1;
                                            ops::i64_store(vm, 0, l306, 0u32, l304)?;
                                            ops::i64_store(vm, 0, l306, 8u32, l305)?;
                                            l307 = l306;
                                            l308 = 100i64;
                                            l309 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l310 = s_i32_1;
                                            ops::i64_store(vm, 0, l310, 0u32, l308)?;
                                            ops::i64_store(vm, 0, l310, 8u32, l309)?;
                                            l311 = l310;
                                            l312 = 32i64;
                                            l313 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l314 = s_i32_1;
                                            ops::i64_store(vm, 0, l314, 0u32, l312)?;
                                            ops::i64_store(vm, 0, l314, 8u32, l313)?;
                                            l315 = l314;
                                            l316 = 114i64;
                                            l317 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l318 = s_i32_1;
                                            ops::i64_store(vm, 0, l318, 0u32, l316)?;
                                            ops::i64_store(vm, 0, l318, 8u32, l317)?;
                                            l319 = l318;
                                            l320 = 111i64;
                                            l321 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l322 = s_i32_1;
                                            ops::i64_store(vm, 0, l322, 0u32, l320)?;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l322, 8u32, l321)?;
                                            l323 = l322;
                                            l324 = 117i64;
                                            l325 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l326 = s_i32_1;
                                            ops::i64_store(vm, 0, l326, 0u32, l324)?;
                                            ops::i64_store(vm, 0, l326, 8u32, l325)?;
                                            l327 = l326;
                                            l328 = 116i64;
                                            l329 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l330 = s_i32_1;
                                            ops::i64_store(vm, 0, l330, 0u32, l328)?;
                                            ops::i64_store(vm, 0, l330, 8u32, l329)?;
                                            l331 = l330;
                                            l332 = 105i64;
                                            l333 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l334 = s_i32_1;
                                            ops::i64_store(vm, 0, l334, 0u32, l332)?;
                                            ops::i64_store(vm, 0, l334, 8u32, l333)?;
                                            l335 = l334;
                                            l336 = 110i64;
                                            l337 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l338 = s_i32_1;
                                            ops::i64_store(vm, 0, l338, 0u32, l336)?;
                                            ops::i64_store(vm, 0, l338, 8u32, l337)?;
                                            l339 = l338;
                                            l340 = 101i64;
                                            l341 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l342 = s_i32_1;
                                            ops::i64_store(vm, 0, l342, 0u32, l340)?;
                                            ops::i64_store(vm, 0, l342, 8u32, l341)?;
                                            l343 = l342;
                                            l344 = 32i64;
                                            l345 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l346 = s_i32_1;
                                            ops::i64_store(vm, 0, l346, 0u32, l344)?;
                                            ops::i64_store(vm, 0, l346, 8u32, l345)?;
                                            l347 = l346;
                                            l348 = 96i64;
                                            l349 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l350 = s_i32_1;
                                            ops::i64_store(vm, 0, l350, 0u32, l348)?;
                                            ops::i64_store(vm, 0, l350, 8u32, l349)?;
                                            l351 = l350;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 80i32, host)?;
                                            l352 = s_i32_1;
                                            ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
                                            ops::i32_store(vm, 0, l352, 4u32, 16i32)?;
                                            ops::i32_store(vm, 0, l352, 8u32, 16i32)?;
                                            ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l352, 16u32, l291)?;
                                            ops::i32_store(vm, 0, l352, 20u32, l295)?;
                                            ops::i32_store(vm, 0, l352, 24u32, l299)?;
                                            ops::i32_store(vm, 0, l352, 28u32, l303)?;
                                            ops::i32_store(vm, 0, l352, 32u32, l307)?;
                                            ops::i32_store(vm, 0, l352, 36u32, l311)?;
                                            ops::i32_store(vm, 0, l352, 40u32, l315)?;
                                            ops::i32_store(vm, 0, l352, 44u32, l319)?;
                                            ops::i32_store(vm, 0, l352, 48u32, l323)?;
                                            ops::i32_store(vm, 0, l352, 52u32, l327)?;
                                            ops::i32_store(vm, 0, l352, 56u32, l331)?;
                                            ops::i32_store(vm, 0, l352, 60u32, l335)?;
                                            ops::i32_store(vm, 0, l352, 64u32, l339)?;
                                            ops::i32_store(vm, 0, l352, 68u32, l343)?;
                                            ops::i32_store(vm, 0, l352, 72u32, l347)?;
                                            ops::i32_store(vm, 0, l352, 76u32, l351)?;
                                            l353 = l352;
                                            l354 = l285;
                                            l355 = 96i64;
                                            l356 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l357 = s_i32_1;
                                            ops::i64_store(vm, 0, l357, 0u32, l355)?;
                                            ops::i64_store(vm, 0, l357, 8u32, l356)?;
                                            l358 = l357;
                                            l359 = 32i64;
                                            l360 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l361 = s_i32_1;
                                            ops::i64_store(vm, 0, l361, 0u32, l359)?;
                                            ops::i64_store(vm, 0, l361, 8u32, l360)?;
                                            l362 = l361;
                                            l363 = 105i64;
                                            l364 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l365 = s_i32_1;
                                            ops::i64_store(vm, 0, l365, 0u32, l363)?;
                                            ops::i64_store(vm, 0, l365, 8u32, l364)?;
                                            l366 = l365;
                                            l367 = 115i64;
                                            l368 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l369 = s_i32_1;
                                            ops::i64_store(vm, 0, l369, 0u32, l367)?;
                                            ops::i64_store(vm, 0, l369, 8u32, l368)?;
                                            l370 = l369;
                                            l371 = 32i64;
                                            l372 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l373 = s_i32_1;
                                            ops::i64_store(vm, 0, l373, 0u32, l371)?;
                                            ops::i64_store(vm, 0, l373, 8u32, l372)?;
                                            l374 = l373;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                            vm.deduct_1(host)?;
                                            l375 = s_i32_1;
                                            ops::i32_store(vm, 0, l375, 0u32, ops::i32_add(l375, 16i32))?;
                                            ops::i32_store(vm, 0, l375, 4u32, 5i32)?;
                                            ops::i32_store(vm, 0, l375, 8u32, 5i32)?;
                                            ops::i32_store(vm, 0, l375, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l375, 16u32, l358)?;
                                            ops::i32_store(vm, 0, l375, 20u32, l362)?;
                                            ops::i32_store(vm, 0, l375, 24u32, l366)?;
                                            ops::i32_store(vm, 0, l375, 28u32, l370)?;
                                            ops::i32_store(vm, 0, l375, 32u32, l374)?;
                                            l376 = l375;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, l284, host)?;
                                            l377 = s_i32_1;
                                            l378 = 32i64;
                                            l379 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l380 = s_i32_1;
                                            ops::i64_store(vm, 0, l380, 0u32, l378)?;
                                            ops::i64_store(vm, 0, l380, 8u32, l379)?;
                                            l381 = l380;
                                            l382 = 108i64;
                                            l383 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l384 = s_i32_1;
                                            ops::i64_store(vm, 0, l384, 0u32, l382)?;
                                            ops::i64_store(vm, 0, l384, 8u32, l383)?;
                                            l385 = l384;
                                            l386 = 105i64;
                                            l387 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l388 = s_i32_1;
                                            ops::i64_store(vm, 0, l388, 0u32, l386)?;
                                            ops::i64_store(vm, 0, l388, 8u32, l387)?;
                                            l389 = l388;
                                            l390 = 110i64;
                                            l391 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l392 = s_i32_1;
                                            ops::i64_store(vm, 0, l392, 0u32, l390)?;
                                            ops::i64_store(vm, 0, l392, 8u32, l391)?;
                                            l393 = l392;
                                            l394 = 101i64;
                                            l395 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l396 = s_i32_1;
                                            ops::i64_store(vm, 0, l396, 0u32, l394)?;
                                            ops::i64_store(vm, 0, l396, 8u32, l395)?;
                                            l397 = l396;
                                            l398 = 115i64;
                                            l399 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l400 = s_i32_1;
                                            ops::i64_store(vm, 0, l400, 0u32, l398)?;
                                            ops::i64_store(vm, 0, l400, 8u32, l399)?;
                                            l401 = l400;
                                            l402 = 32i64;
                                            l403 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l404 = s_i32_1;
                                            ops::i64_store(vm, 0, l404, 0u32, l402)?;
                                            ops::i64_store(vm, 0, l404, 8u32, l403)?;
                                            l405 = l404;
                                            l406 = 108i64;
                                            l407 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l408 = s_i32_1;
                                            ops::i64_store(vm, 0, l408, 0u32, l406)?;
                                            ops::i64_store(vm, 0, l408, 8u32, l407)?;
                                            l409 = l408;
                                            l410 = 111i64;
                                            l411 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l412 = s_i32_1;
                                            ops::i64_store(vm, 0, l412, 0u32, l410)?;
                                            ops::i64_store(vm, 0, l412, 8u32, l411)?;
                                            l413 = l412;
                                            l414 = 110i64;
                                            l415 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l416 = s_i32_1;
                                            ops::i64_store(vm, 0, l416, 0u32, l414)?;
                                            ops::i64_store(vm, 0, l416, 8u32, l415)?;
                                            l417 = l416;
                                            l418 = 103i64;
                                            l419 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l420 = s_i32_1;
                                            ops::i64_store(vm, 0, l420, 0u32, l418)?;
                                            ops::i64_store(vm, 0, l420, 8u32, l419)?;
                                            l421 = l420;
                                            l422 = 32i64;
                                            l423 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l424 = s_i32_1;
                                            ops::i64_store(vm, 0, l424, 0u32, l422)?;
                                            ops::i64_store(vm, 0, l424, 8u32, l423)?;
                                            l425 = l424;
                                            l426 = 40i64;
                                            l427 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l428 = s_i32_1;
                                            ops::i64_store(vm, 0, l428, 0u32, l426)?;
                                            ops::i64_store(vm, 0, l428, 8u32, l427)?;
                                            l429 = l428;
                                            l430 = 108i64;
                                            l431 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l432 = s_i32_1;
                                            ops::i64_store(vm, 0, l432, 0u32, l430)?;
                                            ops::i64_store(vm, 0, l432, 8u32, l431)?;
                                            l433 = l432;
                                            l434 = 105i64;
                                            l435 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l436 = s_i32_1;
                                            ops::i64_store(vm, 0, l436, 0u32, l434)?;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l436, 8u32, l435)?;
                                            l437 = l436;
                                            l438 = 110i64;
                                            l439 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l440 = s_i32_1;
                                            ops::i64_store(vm, 0, l440, 0u32, l438)?;
                                            ops::i64_store(vm, 0, l440, 8u32, l439)?;
                                            l441 = l440;
                                            l442 = 101i64;
                                            l443 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l444 = s_i32_1;
                                            ops::i64_store(vm, 0, l444, 0u32, l442)?;
                                            ops::i64_store(vm, 0, l444, 8u32, l443)?;
                                            l445 = l444;
                                            l446 = 115i64;
                                            l447 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l448 = s_i32_1;
                                            ops::i64_store(vm, 0, l448, 0u32, l446)?;
                                            ops::i64_store(vm, 0, l448, 8u32, l447)?;
                                            l449 = l448;
                                            l450 = 32i64;
                                            l451 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l452 = s_i32_1;
                                            ops::i64_store(vm, 0, l452, 0u32, l450)?;
                                            ops::i64_store(vm, 0, l452, 8u32, l451)?;
                                            l453 = l452;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 92i32, host)?;
                                            l454 = s_i32_1;
                                            ops::i32_store(vm, 0, l454, 0u32, ops::i32_add(l454, 16i32))?;
                                            ops::i32_store(vm, 0, l454, 4u32, 19i32)?;
                                            ops::i32_store(vm, 0, l454, 8u32, 19i32)?;
                                            ops::i32_store(vm, 0, l454, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l454, 16u32, l381)?;
                                            ops::i32_store(vm, 0, l454, 20u32, l385)?;
                                            ops::i32_store(vm, 0, l454, 24u32, l389)?;
                                            ops::i32_store(vm, 0, l454, 28u32, l393)?;
                                            ops::i32_store(vm, 0, l454, 32u32, l397)?;
                                            ops::i32_store(vm, 0, l454, 36u32, l401)?;
                                            ops::i32_store(vm, 0, l454, 40u32, l405)?;
                                            ops::i32_store(vm, 0, l454, 44u32, l409)?;
                                            ops::i32_store(vm, 0, l454, 48u32, l413)?;
                                            ops::i32_store(vm, 0, l454, 52u32, l417)?;
                                            ops::i32_store(vm, 0, l454, 56u32, l421)?;
                                            ops::i32_store(vm, 0, l454, 60u32, l425)?;
                                            ops::i32_store(vm, 0, l454, 64u32, l429)?;
                                            ops::i32_store(vm, 0, l454, 68u32, l433)?;
                                            ops::i32_store(vm, 0, l454, 72u32, l437)?;
                                            ops::i32_store(vm, 0, l454, 76u32, l441)?;
                                            ops::i32_store(vm, 0, l454, 80u32, l445)?;
                                            ops::i32_store(vm, 0, l454, 84u32, l449)?;
                                            ops::i32_store(vm, 0, l454, 88u32, l453)?;
                                            l455 = l454;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(l6, 1i64), host)?;
                                            l456 = s_i32_1;
                                            l457 = 46i64;
                                            l458 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l459 = s_i32_1;
                                            ops::i64_store(vm, 0, l459, 0u32, l457)?;
                                            ops::i64_store(vm, 0, l459, 8u32, l458)?;
                                            l460 = l459;
                                            l461 = 46i64;
                                            l462 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l463 = s_i32_1;
                                            ops::i64_store(vm, 0, l463, 0u32, l461)?;
                                            ops::i64_store(vm, 0, l463, 8u32, l462)?;
                                            l464 = l463;
                                            l465 = 61i64;
                                            l466 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l467 = s_i32_1;
                                            ops::i64_store(vm, 0, l467, 0u32, l465)?;
                                            ops::i64_store(vm, 0, l467, 8u32, l466)?;
                                            l468 = l467;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                                            l469 = s_i32_1;
                                            ops::i32_store(vm, 0, l469, 0u32, ops::i32_add(l469, 16i32))?;
                                            ops::i32_store(vm, 0, l469, 4u32, 3i32)?;
                                            ops::i32_store(vm, 0, l469, 8u32, 3i32)?;
                                            ops::i32_store(vm, 0, l469, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l469, 16u32, l460)?;
                                            ops::i32_store(vm, 0, l469, 20u32, l464)?;
                                            ops::i32_store(vm, 0, l469, 24u32, l468)?;
                                            l470 = l469;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_add(l283, 1i64), host)?;
                                            l471 = s_i32_1;
                                            l472 = 59i64;
                                            l473 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l474 = s_i32_1;
                                            ops::i64_store(vm, 0, l474, 0u32, l472)?;
                                            ops::i64_store(vm, 0, l474, 8u32, l473)?;
                                            l475 = l474;
                                            l476 = 32i64;
                                            l477 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l478 = s_i32_1;
                                            ops::i64_store(vm, 0, l478, 0u32, l476)?;
                                            ops::i64_store(vm, 0, l478, 8u32, l477)?;
                                            l479 = l478;
                                            l480 = 101i64;
                                            vm.deduct_1(host)?;
                                            l481 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l482 = s_i32_1;
                                            ops::i64_store(vm, 0, l482, 0u32, l480)?;
                                            ops::i64_store(vm, 0, l482, 8u32, l481)?;
                                            l483 = l482;
                                            l484 = 120i64;
                                            l485 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l486 = s_i32_1;
                                            ops::i64_store(vm, 0, l486, 0u32, l484)?;
                                            ops::i64_store(vm, 0, l486, 8u32, l485)?;
                                            l487 = l486;
                                            l488 = 99i64;
                                            l489 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l490 = s_i32_1;
                                            ops::i64_store(vm, 0, l490, 0u32, l488)?;
                                            ops::i64_store(vm, 0, l490, 8u32, l489)?;
                                            l491 = l490;
                                            l492 = 101i64;
                                            l493 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l494 = s_i32_1;
                                            ops::i64_store(vm, 0, l494, 0u32, l492)?;
                                            ops::i64_store(vm, 0, l494, 8u32, l493)?;
                                            l495 = l494;
                                            l496 = 101i64;
                                            l497 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l498 = s_i32_1;
                                            ops::i64_store(vm, 0, l498, 0u32, l496)?;
                                            ops::i64_store(vm, 0, l498, 8u32, l497)?;
                                            l499 = l498;
                                            l500 = 100i64;
                                            l501 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l502 = s_i32_1;
                                            ops::i64_store(vm, 0, l502, 0u32, l500)?;
                                            ops::i64_store(vm, 0, l502, 8u32, l501)?;
                                            l503 = l502;
                                            l504 = 115i64;
                                            l505 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l506 = s_i32_1;
                                            ops::i64_store(vm, 0, l506, 0u32, l504)?;
                                            ops::i64_store(vm, 0, l506, 8u32, l505)?;
                                            l507 = l506;
                                            l508 = 32i64;
                                            l509 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l510 = s_i32_1;
                                            ops::i64_store(vm, 0, l510, 0u32, l508)?;
                                            ops::i64_store(vm, 0, l510, 8u32, l509)?;
                                            l511 = l510;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
                                            l512 = s_i32_1;
                                            ops::i32_store(vm, 0, l512, 0u32, ops::i32_add(l512, 16i32))?;
                                            ops::i32_store(vm, 0, l512, 4u32, 10i32)?;
                                            ops::i32_store(vm, 0, l512, 8u32, 10i32)?;
                                            ops::i32_store(vm, 0, l512, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l512, 16u32, l475)?;
                                            ops::i32_store(vm, 0, l512, 20u32, l479)?;
                                            ops::i32_store(vm, 0, l512, 24u32, l483)?;
                                            ops::i32_store(vm, 0, l512, 28u32, l487)?;
                                            ops::i32_store(vm, 0, l512, 32u32, l491)?;
                                            ops::i32_store(vm, 0, l512, 36u32, l495)?;
                                            ops::i32_store(vm, 0, l512, 40u32, l499)?;
                                            ops::i32_store(vm, 0, l512, 44u32, l503)?;
                                            ops::i32_store(vm, 0, l512, 48u32, l507)?;
                                            ops::i32_store(vm, 0, l512, 52u32, l511)?;
                                            l513 = l512;
                                            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                                            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, s_i64_1, host)?;
                                            l514 = s_i32_1;
                                            l515 = 45i64;
                                            l516 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l517 = s_i32_1;
                                            ops::i64_store(vm, 0, l517, 0u32, l515)?;
                                            ops::i64_store(vm, 0, l517, 8u32, l516)?;
                                            l518 = l517;
                                            l519 = 108i64;
                                            l520 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l521 = s_i32_1;
                                            ops::i64_store(vm, 0, l521, 0u32, l519)?;
                                            ops::i64_store(vm, 0, l521, 8u32, l520)?;
                                            l522 = l521;
                                            l523 = 105i64;
                                            l524 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l525 = s_i32_1;
                                            ops::i64_store(vm, 0, l525, 0u32, l523)?;
                                            ops::i64_store(vm, 0, l525, 8u32, l524)?;
                                            l526 = l525;
                                            l527 = 110i64;
                                            l528 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l529 = s_i32_1;
                                            ops::i64_store(vm, 0, l529, 0u32, l527)?;
                                            ops::i64_store(vm, 0, l529, 8u32, l528)?;
                                            l530 = l529;
                                            l531 = 101i64;
                                            l532 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l533 = s_i32_1;
                                            ops::i64_store(vm, 0, l533, 0u32, l531)?;
                                            ops::i64_store(vm, 0, l533, 8u32, l532)?;
                                            l534 = l533;
                                            l535 = 32i64;
                                            l536 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l537 = s_i32_1;
                                            ops::i64_store(vm, 0, l537, 0u32, l535)?;
                                            vm.deduct_1(host)?;
                                            ops::i64_store(vm, 0, l537, 8u32, l536)?;
                                            l538 = l537;
                                            l539 = 108i64;
                                            l540 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l541 = s_i32_1;
                                            ops::i64_store(vm, 0, l541, 0u32, l539)?;
                                            ops::i64_store(vm, 0, l541, 8u32, l540)?;
                                            l542 = l541;
                                            l543 = 105i64;
                                            l544 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l545 = s_i32_1;
                                            ops::i64_store(vm, 0, l545, 0u32, l543)?;
                                            ops::i64_store(vm, 0, l545, 8u32, l544)?;
                                            l546 = l545;
                                            l547 = 109i64;
                                            l548 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l549 = s_i32_1;
                                            ops::i64_store(vm, 0, l549, 0u32, l547)?;
                                            ops::i64_store(vm, 0, l549, 8u32, l548)?;
                                            l550 = l549;
                                            l551 = 105i64;
                                            l552 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l553 = s_i32_1;
                                            ops::i64_store(vm, 0, l553, 0u32, l551)?;
                                            ops::i64_store(vm, 0, l553, 8u32, l552)?;
                                            l554 = l553;
                                            l555 = 116i64;
                                            l556 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l557 = s_i32_1;
                                            ops::i64_store(vm, 0, l557, 0u32, l555)?;
                                            ops::i64_store(vm, 0, l557, 8u32, l556)?;
                                            l558 = l557;
                                            l559 = 41i64;
                                            l560 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l561 = s_i32_1;
                                            ops::i64_store(vm, 0, l561, 0u32, l559)?;
                                            ops::i64_store(vm, 0, l561, 8u32, l560)?;
                                            l562 = l561;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 64i32, host)?;
                                            l563 = s_i32_1;
                                            ops::i32_store(vm, 0, l563, 0u32, ops::i32_add(l563, 16i32))?;
                                            ops::i32_store(vm, 0, l563, 4u32, 12i32)?;
                                            ops::i32_store(vm, 0, l563, 8u32, 12i32)?;
                                            ops::i32_store(vm, 0, l563, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l563, 16u32, l518)?;
                                            ops::i32_store(vm, 0, l563, 20u32, l522)?;
                                            ops::i32_store(vm, 0, l563, 24u32, l526)?;
                                            ops::i32_store(vm, 0, l563, 28u32, l530)?;
                                            ops::i32_store(vm, 0, l563, 32u32, l534)?;
                                            ops::i32_store(vm, 0, l563, 36u32, l538)?;
                                            ops::i32_store(vm, 0, l563, 40u32, l542)?;
                                            ops::i32_store(vm, 0, l563, 44u32, l546)?;
                                            ops::i32_store(vm, 0, l563, 48u32, l550)?;
                                            ops::i32_store(vm, 0, l563, 52u32, l554)?;
                                            ops::i32_store(vm, 0, l563, 56u32, l558)?;
                                            ops::i32_store(vm, 0, l563, 60u32, l562)?;
                                            l564 = l563;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 60i32, host)?;
                                            l565 = s_i32_1;
                                            ops::i32_store(vm, 0, l565, 0u32, ops::i32_add(l565, 16i32))?;
                                            ops::i32_store(vm, 0, l565, 4u32, 11i32)?;
                                            ops::i32_store(vm, 0, l565, 8u32, 11i32)?;
                                            ops::i32_store(vm, 0, l565, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l565, 16u32, l353)?;
                                            ops::i32_store(vm, 0, l565, 20u32, l354)?;
                                            ops::i32_store(vm, 0, l565, 24u32, l376)?;
                                            ops::i32_store(vm, 0, l565, 28u32, l377)?;
                                            ops::i32_store(vm, 0, l565, 32u32, l455)?;
                                            ops::i32_store(vm, 0, l565, 36u32, l456)?;
                                            ops::i32_store(vm, 0, l565, 40u32, l470)?;
                                            ops::i32_store(vm, 0, l565, 44u32, l471)?;
                                            ops::i32_store(vm, 0, l565, 48u32, l513)?;
                                            ops::i32_store(vm, 0, l565, 52u32, l514)?;
                                            ops::i32_store(vm, 0, l565, 56u32, l564)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l565, host)?;
                                            l566 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                            l567 = s_i32_1;
                                            ops::i32_store(vm, 0, l567, 0u32, l286)?;
                                            ops::i64_store(vm, 0, l567, 8u32, l287)?;
                                            ops::i32_store(vm, 0, l567, 16u32, l566)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l567, host)?;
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
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    l568 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l568);
    }

    #[inline(never)]
    pub fn f_83f5108ac2d1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l3, 4i64) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store8(vm, 0, l6, 1u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l2, ops::i64_sub(l3, 4i64), l3, host)?;
    l8 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 46i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 108i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 51i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l10)?;
            ops::i32_store8(vm, 0, l12, 1u32, l11)?;
            s_i32_0 = l12;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 46i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 115i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 114i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 51i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l13, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l14 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    l15 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l16, 1u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l17 = s_i32_1;
                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                    ops::i32_store(vm, 0, l17, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l17, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l17, 16u32, 46i32)?;
                    ops::i32_store8(vm, 0, l17, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l17, 18u32, 109i32)?;
                    ops::i32_store8(vm, 0, l17, 19u32, 51i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l17, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            l18 = 1i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
                            l19 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                            ops::i32_store8(vm, 0, l20, 1u32, l19)?;
                            s_i32_0 = l20;
                        } else {
                            l21 = 0i32;
                            l22 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l23 = s_i32_0;
                            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                            ops::i32_store8(vm, 0, l23, 1u32, l22)?;
                            s_i32_0 = l23;
                        }
                    }
                }
            }
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_140fe917dbec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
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
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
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
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    l6 = l4;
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l10, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
            }
            l9 = ops::i32_add(l9, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l0, l11, l12, l1, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l11, l12, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, s_i32_1, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l0, l12, host)?;
    l14 = s_i32_0;
    l15 = 0i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 2i64, host)?;
    l17 = s_i32_0;
    l19 = 0i32;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store8(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l18 = l21;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l22 = ops::i64_extend_i32_u(s_i32_0);
    l23 = 0i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l23, l22)) != 0 {
                break 'blk_4;
            }
            l24 = l11;
            l25 = l23;
            s_i32_1 = ops::i32_load(vm, 0, l24, 4u32)?;
            'blk_6: {
                if ops::i64_lt_u(l25, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l26 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l24, l25, host)?;
                    l27 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l26)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                } else {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    s_i32_0 = l32;
                }
            }
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    s_i32_0 = l35;
                }
            }
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l36, host)?;
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
            'blk_8: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l12, l23, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 15usize, l36, host)?;
                    l38 = s_i64_0;
                    l39 = 0i32;
                    l40 = l18;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                        } else {
                            s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
                            l41 = s_i64_0;
                            'blk_11: {
                                if ops::i64_gt_u(l38, l41) != 0 {
                                    l39 = 1i32;
                                } else {
                                    l42 = 0i32;
                                    l43 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                                    l44 = s_i32_0;
                                    ops::i32_store8(vm, 0, l44, 0u32, l42)?;
                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                    l18 = l44;
                                }
                            }
                        }
                    }
                    'blk_12: {
                        if ops::i32_eqz(l39) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l37, host)?;
                            l45 = 116i64;
                            l46 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            l49 = 101i64;
                            l50 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                            l51 = s_i32_1;
                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                            l52 = l51;
                            l53 = 115i64;
                            l54 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                            l55 = s_i32_1;
                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                            l56 = l55;
                            l57 = 116i64;
                            l58 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                            l59 = s_i32_1;
                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                            l60 = l59;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 32i32, host)?;
                            l61 = s_i32_1;
                            ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                            ops::i32_store(vm, 0, l61, 4u32, 4i32)?;
                            ops::i32_store(vm, 0, l61, 8u32, 4i32)?;
                            ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l61, 16u32, l48)?;
                            ops::i32_store(vm, 0, l61, 20u32, l52)?;
                            ops::i32_store(vm, 0, l61, 24u32, l56)?;
                            ops::i32_store(vm, 0, l61, 28u32, l60)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, l61, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 21i32, host)?;
                                    l62 = s_i32_1;
                                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                                    ops::i32_store(vm, 0, l62, 4u32, 5i32)?;
                                    ops::i32_store(vm, 0, l62, 8u32, 5i32)?;
                                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l62, 16u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l62, 17u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l62, 18u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l62, 19u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l62, 20u32, 32i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l37, l62, host)?;
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    l63 = 1i32;
                                    l64 = l38;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
                                    l65 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l65, 0u32, l63)?;
                                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                                    l18 = l65;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l36, 0i32, host)?;
                                    l66 = s_i32_0;
                                    l67 = 0i64;
                                    vm.deduct_1(host)?;
                                    l68 = l66;
                                    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
                                    l69 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                                    l70 = s_i32_0;
                                    l71 = 0i32;
                                    'blk_15: {
                                        'blk_16: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l71, l70) != 0 {
                                                break 'blk_15;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l69, ops::i32_mul(l71, 4i32)), 0u32)?;
                                            l72 = s_i32_0;
                                            'blk_17: {
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l72, host)?;
                                                'blk_18: {
                                                    if s_i32_0 != 0 {
                                                        l67 = ops::i64_add(l67, 1i64);
                                                    } else {
                                                    }
                                                }
                                            }
                                            l71 = ops::i32_add(l71, 1i32);
                                            continue 'blk_16;
                                            break 'blk_16;
                                        }
                                    }
                                    'blk_19: {
                                        if ops::i64_gt_u(l67, 0i64) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 21usize, l11, l12, l23, host)?;
                                            l73 = s_i32_0;
                                            l74 = 0i64;
                                            'blk_20: {
                                                'blk_21: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l74, l67)) != 0 {
                                                        break 'blk_20;
                                                    }
                                                    l15 = ops::i64_add(l15, 1i64);
                                                    'blk_22: {
                                                        if l73 != 0 {
                                                            l16 = ops::i64_add(l16, 1i64);
                                                        } else {
                                                            l75 = l0;
                                                            l76 = ops::i64_add(l23, 1i64);
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l37, host)?;
                                                            l77 = s_i32_1;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 20i32, host)?;
                                                            l78 = s_i32_1;
                                                            ops::i32_store(vm, 0, l78, 0u32, l75)?;
                                                            ops::i64_store(vm, 0, l78, 8u32, l76)?;
                                                            ops::i32_store(vm, 0, l78, 16u32, l77)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l17, l78, host)?;
                                                        }
                                                    }
                                                    l74 = ops::i64_add(l74, 1i64);
                                                    continue 'blk_21;
                                                    break 'blk_21;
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
                } else {
                }
            }
            l23 = ops::i64_add(l23, 1i64);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l79 = 1i64;
    l80 = l13;
    l81 = l15;
    l82 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l17, host)?;
    l83 = s_i32_0;
    l84 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 40i32, host)?;
    l85 = s_i32_0;
    ops::i64_store(vm, 0, l85, 0u32, l79)?;
    ops::i32_store(vm, 0, l85, 8u32, l80)?;
    ops::i64_store(vm, 0, l85, 16u32, l81)?;
    ops::i64_store(vm, 0, l85, 24u32, l82)?;
    ops::i32_store(vm, 0, l85, 32u32, l83)?;
    ops::i32_store(vm, 0, l85, 36u32, l84)?;
    l86 = l85;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l86);
    }

    #[inline(never)]
    pub fn f_cc717afd4b8a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l4 = s_i32_0;
    l5 = l1;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l3;
    let __t1 = l4;
    let __t2 = l5;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 1usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_cc717afd4b8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cc717afd4b8a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_477430bc7b82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_a7a186cacb4a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    l4 = l3;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            l4 = ops::i64_sub(l4, 1i64);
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
            l17 = 10i64;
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
                    l22 = ops::i64_sub(l3, ops::i64_add(l4, 1i64));
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l22);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l23 = l3;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_804c612c7f7e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = l4;
    l6 = 0i32;
    l7 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l5, 0i64)) != 0 {
                break 'blk_1;
            }
            l5 = ops::i64_sub(l5, 1i64);
            l8 = l3;
            l9 = l5;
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
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l17)?;
                    s_i32_0 = l18;
                }
            }
            l19 = 1i32;
            l20 = 10i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l24 = s_i32_1;
            ops::i32_store8(vm, 0, l24, 0u32, l19)?;
            ops::i32_store(vm, 0, l24, 4u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l24, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l6 = 1i32;
                    l7 = ops::i64_add(l5, 1i64);
                    break 'blk_1;
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_5: {
        if ops::i32_eqz(l6) != 0 {
            l25 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    l26 = 0i64;
    l27 = l7;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l27, l4)) != 0 {
                break 'blk_6;
            }
            l28 = l3;
            l29 = l27;
            s_i32_1 = ops::i32_load(vm, 0, l28, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l30 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l28, l29, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    s_i32_0 = l32;
                } else {
                    l33 = 0i32;
                    l34 = 0i64;
                    l35 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l36 = s_i32_0;
                    ops::i64_store(vm, 0, l36, 0u32, l34)?;
                    ops::i64_store(vm, 0, l36, 8u32, l35)?;
                    l37 = l36;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l33)?;
                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                    s_i32_0 = l38;
                }
            }
            l39 = 1i32;
            l40 = 32i64;
            l41 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l42 = s_i32_1;
            ops::i64_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l44 = s_i32_1;
            ops::i32_store8(vm, 0, l44, 0u32, l39)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l44, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l26 = ops::i64_add(l26, 1i64);
                    l27 = ops::i64_add(l27, 1i64);
                } else {
                    break 'blk_6;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l45 = l26;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_9292fb0b8694_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l4, l1) != 0 {
            l5 = l0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    l6 = l3;
    l7 = 0i64;
    l8 = ops::i64_sub(l4, l1);
    'blk_2: {
        if ops::i64_le_u(l7, l8) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = ops::i64_le_u(l8, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, l8, host)?;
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
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l18;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
            s_i32_0 = l0;
        }
    }
    l19 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
    }

    #[inline(never)]
    pub fn f_9292fb0b8694(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9292fb0b8694_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f488d50661c2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            l4 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, l1, host)?;
    l5 = s_i32_0;
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l1)) != 0 {
                break 'blk_2;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l5, l0, host)?;
            l6 = ops::i64_add(l6, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l5, host)?;
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t0 = l8;
    let __t1 = l9;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_f488d50661c2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f488d50661c2_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cec5d390c212_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 32i64;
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
    l8 = l0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l7;
    let __t1 = l8;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_cec5d390c212(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cec5d390c212_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_09dc6c03a984(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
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
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 0i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 48i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l9, 16u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 32i64, host)?;
    l11 = s_i32_0;
    l12 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l15 = s_i32_1;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l15, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l16 = 15i64;
            l17 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_1;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l18, host)?;
            l19 = s_i32_0;
            l20 = 10i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l19, l22, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l23 = 48i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l25, l19, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                } else {
                    l26 = 87i64;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l28, l19, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                }
            }
            l29 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l29, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l12, 4i32, host)?;
            l30 = s_i32_0;
            l31 = 0i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                } else {
                    s_i32_0 = l34;
                }
            }
            l12 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l11, host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l37 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l37, 0i64)) != 0 {
                break 'blk_6;
            }
            l37 = ops::i64_sub(l37, 1i64);
            l38 = l35;
            l39 = l37;
            s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l38, l39, host)?;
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
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                    l50 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l36, l50, host)?;
                } else {
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l36, host)?;
    l51 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_ea25f893113a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = l0;
    l3 = 4i32;
    'blk_1: {
        if ops::i32_ge_u(l3, 8i32) != 0 {
            l4 = 0i32;
            l5 = 0i32;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 1u32, l5)?;
            ops::i32_store8(vm, 0, l7, 2u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store8(vm, 0, l11, 1u32, l9)?;
            ops::i32_store8(vm, 0, l11, 2u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    l13 = 0i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 1u32)?;
        } else {
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    l15 = ops::i32_and(ops::i32_and(l0, 15i32), 255i32);
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l14, 10i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_add(48i32, l14), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_add(87i32, l14), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l15, 10i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_add(48i32, l15), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, ops::i32_and(ops::i32_add(87i32, l15), 255i32), host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
        }
    }
    l17 = s_i32_0;
    l18 = l16;
    l19 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 16u32, l18)?;
    ops::i32_store(vm, 0, l20, 20u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_fd989a18b022(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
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
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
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
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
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
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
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
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l3 = 0i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l13 = ops::i64_add(l13, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l13, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l14 = 0i32;
            l15 = 0i64;
            l16 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l14)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l23);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l24 = ops::i64_extend_i32_u(s_i32_0);
    l26 = 0i64;
    l27 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_0;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    l25 = l28;
    l29 = 0i64;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, l24)) != 0 {
                break 'blk_4;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l13, host)?;
            l30 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l30, s_i32_1) != 0 {
                    'blk_7: {
                        if ops::i64_eq(l29, 0i64) != 0 {
                            l31 = 0i32;
                            l32 = 0i64;
                            l33 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l34 = s_i32_0;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            l35 = l34;
                            l36 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l37 = s_i32_0;
                            ops::i32_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            l38 = l37;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l31)?;
                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                            l40 = l39;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l40);
                        } else {
                        }
                    }
                    l41 = 1i32;
                    l42 = l25;
                    l43 = ops::i64_add(l13, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l46 = s_i32_0;
                    ops::i32_store8(vm, 0, l46, 0u32, l41)?;
                    ops::i32_store(vm, 0, l46, 4u32, l45)?;
                    l47 = l46;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l47);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_lt_u(l30, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_gt_u(l30, s_i32_1);
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    l48 = 0i32;
                    l49 = 0i64;
                    l50 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    l53 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store8(vm, 0, l56, 0u32, l48)?;
                    ops::i32_store(vm, 0, l56, 4u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l57);
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, ops::i32_sub(l30, s_i32_1), host)?;
            l58 = s_i32_0;
            l59 = 64i64;
            l60 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_1;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l25, l61, host)?;
            l62 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 8u32)?;
                    l63 = s_i32_0;
                    l64 = 0i32;
                    l65 = 0i64;
                    l66 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i64_store(vm, 0, l67, 0u32, l65)?;
                    ops::i64_store(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    l69 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l64)?;
                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                    l73 = l72;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l73);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l74, l58, host)?;
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l75, 0u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l75, 8u32)?;
                            l76 = s_i32_0;
                            l77 = 0i32;
                            l78 = 0i64;
                            l79 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l80 = s_i32_0;
                            ops::i64_store(vm, 0, l80, 0u32, l78)?;
                            ops::i64_store(vm, 0, l80, 8u32, l79)?;
                            l81 = l80;
                            l82 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l83 = s_i32_0;
                            ops::i32_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l85 = s_i32_0;
                            ops::i32_store8(vm, 0, l85, 0u32, l77)?;
                            ops::i32_store(vm, 0, l85, 4u32, l84)?;
                            l86 = l85;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l86);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
                            l87 = s_i32_0;
                            l25 = l87;
                        }
                    }
                }
            }
            l29 = ops::i64_add(l29, 1i64);
            l13 = ops::i64_add(l13, 1i64);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    l88 = 0i32;
    l89 = 0i64;
    l90 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    l93 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l96 = s_i32_0;
    ops::i32_store8(vm, 0, l96, 0u32, l88)?;
    ops::i32_store(vm, 0, l96, 4u32, l95)?;
    l97 = l96;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_7ff0542d0c71(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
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
    let mut l48: i32 = 0i32;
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
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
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
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 8i64), host)?;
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
            l5 = l0;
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
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                } else {
                    break 'blk_1;
                }
            }
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l18, host)?;
            l19 = s_i32_0;
            l20 = 64i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, l22, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l23 = 64i64;
                    l24 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_1;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l25, host)?;
                    l26 = 64i64;
                    l27 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l28 = s_i32_1;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l28, host)?;
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                    l29 = 1114111i64;
                    l30 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_1;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l31, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l32 = 55296i64;
                            l33 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l34 = s_i32_1;
                            ops::i64_store(vm, 0, l34, 0u32, l32)?;
                            ops::i64_store(vm, 0, l34, 8u32, l33)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l34, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l35 = 57343i64;
                                    l36 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l37 = s_i32_1;
                                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l37, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    l38 = 64i64;
                                    l39 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l40 = s_i32_1;
                                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l40, host)?;
                                    l41 = 117i64;
                                    l42 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l43 = s_i32_1;
                                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l43, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l19, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, s_i32_1, host)?;
                                    l44 = 64i64;
                                    l45 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l46 = s_i32_1;
                                    ops::i64_store(vm, 0, l46, 0u32, l44)?;
                                    ops::i64_store(vm, 0, l46, 8u32, l45)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l46, host)?;
                                } else {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l18, host)?;
                                }
                            }
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l19, s_i32_1, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l4, 1i64), host)?;
                                    l47 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                            l48 = s_i32_0;
                                            l49 = 64i64;
                                            l50 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l51 = s_i32_1;
                                            ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                            ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l51, host)?;
                                            l52 = 76i64;
                                            l53 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l54 = s_i32_1;
                                            ops::i64_store(vm, 0, l54, 0u32, l52)?;
                                            ops::i64_store(vm, 0, l54, 8u32, l53)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l54, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l48, 0u32)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_1, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, s_i32_1, host)?;
                                            l55 = 64i64;
                                            l56 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l57 = s_i32_1;
                                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l57, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l48, 8u32)?;
                                            l4 = s_i64_0;
                                        } else {
                                            l58 = 64i64;
                                            l59 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l60 = s_i32_1;
                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                            l61 = l60;
                                            l62 = 50i64;
                                            l63 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l64 = s_i32_1;
                                            ops::i64_store(vm, 0, l64, 0u32, l62)?;
                                            ops::i64_store(vm, 0, l64, 8u32, l63)?;
                                            l65 = l64;
                                            l66 = 57i64;
                                            l67 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l68 = s_i32_1;
                                            ops::i64_store(vm, 0, l68, 0u32, l66)?;
                                            ops::i64_store(vm, 0, l68, 8u32, l67)?;
                                            l69 = l68;
                                            l70 = 54i64;
                                            l71 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l72 = s_i32_1;
                                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                            l73 = l72;
                                            l74 = 64i64;
                                            l75 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l76 = s_i32_1;
                                            ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                            ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                            l77 = l76;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                            l78 = s_i32_1;
                                            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                                            ops::i32_store(vm, 0, l78, 4u32, 5i32)?;
                                            ops::i32_store(vm, 0, l78, 8u32, 5i32)?;
                                            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                                            ops::i32_store(vm, 0, l78, 16u32, l61)?;
                                            ops::i32_store(vm, 0, l78, 20u32, l65)?;
                                            ops::i32_store(vm, 0, l78, 24u32, l69)?;
                                            ops::i32_store(vm, 0, l78, 28u32, l73)?;
                                            ops::i32_store(vm, 0, l78, 32u32, l77)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, l78, host)?;
                                            l4 = ops::i64_add(l4, 1i64);
                                        }
                                    }
                                } else {
                                    l79 = 1114112i64;
                                    l80 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l81 = s_i32_1;
                                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l81, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l82 = 2228223i64;
                                            l83 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l84 = s_i32_1;
                                            ops::i64_store(vm, 0, l84, 0u32, l82)?;
                                            ops::i64_store(vm, 0, l84, 8u32, l83)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l84, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l85 = 1114112i64;
                                            l86 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l87 = s_i32_1;
                                            ops::i64_store(vm, 0, l87, 0u32, l85)?;
                                            ops::i64_store(vm, 0, l87, 8u32, l86)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l19, l87, host)?;
                                            l88 = s_i32_0;
                                            l89 = 64i64;
                                            l90 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l91 = s_i32_1;
                                            ops::i64_store(vm, 0, l91, 0u32, l89)?;
                                            ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l91, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l88, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, s_i32_1, host)?;
                                            l92 = 64i64;
                                            l93 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l94 = s_i32_1;
                                            ops::i64_store(vm, 0, l94, 0u32, l92)?;
                                            ops::i64_store(vm, 0, l94, 8u32, l93)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l94, host)?;
                                            l4 = ops::i64_add(l4, 1i64);
                                        } else {
                                            l95 = 2228224i64;
                                            l96 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l97 = s_i32_1;
                                            ops::i64_store(vm, 0, l97, 0u32, l95)?;
                                            ops::i64_store(vm, 0, l97, 8u32, l96)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l19, l97, host)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    l98 = 3342335i64;
                                                    l99 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l100 = s_i32_1;
                                                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l100, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_14: {
                                                if s_i32_0 != 0 {
                                                    l101 = 2228224i64;
                                                    l102 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l103 = s_i32_1;
                                                    ops::i64_store(vm, 0, l103, 0u32, l101)?;
                                                    ops::i64_store(vm, 0, l103, 8u32, l102)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l19, l103, host)?;
                                                    l104 = s_i32_0;
                                                    l105 = 64i64;
                                                    l106 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l107 = s_i32_1;
                                                    ops::i64_store(vm, 0, l107, 0u32, l105)?;
                                                    ops::i64_store(vm, 0, l107, 8u32, l106)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l107, host)?;
                                                    l108 = 102i64;
                                                    l109 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l110 = s_i32_1;
                                                    ops::i64_store(vm, 0, l110, 0u32, l108)?;
                                                    ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l110, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l104, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, s_i32_1, host)?;
                                                    l111 = 64i64;
                                                    l112 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l113 = s_i32_1;
                                                    ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                                    ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l113, host)?;
                                                    l4 = ops::i64_add(l4, 1i64);
                                                } else {
                                                    l114 = 64i64;
                                                    l115 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l116 = s_i32_1;
                                                    ops::i64_store(vm, 0, l116, 0u32, l114)?;
                                                    ops::i64_store(vm, 0, l116, 8u32, l115)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l116, host)?;
                                                    l117 = 108i64;
                                                    l118 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l119 = s_i32_1;
                                                    ops::i64_store(vm, 0, l119, 0u32, l117)?;
                                                    ops::i64_store(vm, 0, l119, 8u32, l118)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l119, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l19, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, s_i32_1, host)?;
                                                    l120 = 64i64;
                                                    l121 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l122 = s_i32_1;
                                                    ops::i64_store(vm, 0, l122, 0u32, l120)?;
                                                    ops::i64_store(vm, 0, l122, 8u32, l121)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l122, host)?;
                                                    l4 = ops::i64_add(l4, 1i64);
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l2, host)?;
    l123 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_a14ec1065a9c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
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
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 8i64), host)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l8, host)?;
                l9 = s_i32_0;
                l10 = 34i64;
                l11 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l12 = s_i32_1;
                ops::i64_store(vm, 0, l12, 0u32, l10)?;
                ops::i64_store(vm, 0, l12, 8u32, l11)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l12, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l13 = 47i64;
                        l14 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l15 = s_i32_1;
                        ops::i64_store(vm, 0, l15, 0u32, l13)?;
                        ops::i64_store(vm, 0, l15, 8u32, l14)?;
                        l16 = l15;
                        l17 = 34i64;
                        l18 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l19 = s_i32_1;
                        ops::i64_store(vm, 0, l19, 0u32, l17)?;
                        ops::i64_store(vm, 0, l19, 8u32, l18)?;
                        l20 = l19;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                        l21 = s_i32_1;
                        ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                        ops::i32_store(vm, 0, l21, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l21, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l21, 16u32, l16)?;
                        ops::i32_store(vm, 0, l21, 20u32, l20)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l21, host)?;
                    } else {
                        l22 = 47i64;
                        l23 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l24 = s_i32_1;
                        ops::i64_store(vm, 0, l24, 0u32, l22)?;
                        ops::i64_store(vm, 0, l24, 8u32, l23)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l24, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                l25 = 47i64;
                                l26 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l27 = s_i32_1;
                                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                                l28 = l27;
                                l29 = 47i64;
                                l30 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l31 = s_i32_1;
                                ops::i64_store(vm, 0, l31, 0u32, l29)?;
                                ops::i64_store(vm, 0, l31, 8u32, l30)?;
                                l32 = l31;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                l33 = s_i32_1;
                                ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                                ops::i32_store(vm, 0, l33, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l33, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l33, 16u32, l28)?;
                                ops::i32_store(vm, 0, l33, 20u32, l32)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l33, host)?;
                            } else {
                                l34 = 0i64;
                                l35 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l36 = s_i32_1;
                                ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l36, host)?;
                                'blk_6: {
                                    if s_i32_0 != 0 {
                                        l37 = 47i64;
                                        l38 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l39 = s_i32_1;
                                        ops::i64_store(vm, 0, l39, 0u32, l37)?;
                                        ops::i64_store(vm, 0, l39, 8u32, l38)?;
                                        l40 = l39;
                                        l41 = 48i64;
                                        l42 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l43 = s_i32_1;
                                        ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                        ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                        l44 = l43;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                        l45 = s_i32_1;
                                        ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                        ops::i32_store(vm, 0, l45, 4u32, 2i32)?;
                                        ops::i32_store(vm, 0, l45, 8u32, 2i32)?;
                                        ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l45, 16u32, l40)?;
                                        ops::i32_store(vm, 0, l45, 20u32, l44)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l45, host)?;
                                    } else {
                                        l46 = 7i64;
                                        l47 = 0i64;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l48 = s_i32_1;
                                        ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                        ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l48, host)?;
                                        'blk_7: {
                                            if s_i32_0 != 0 {
                                                l49 = 47i64;
                                                l50 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l51 = s_i32_1;
                                                ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                                ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                                l52 = l51;
                                                l53 = 97i64;
                                                l54 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l55 = s_i32_1;
                                                ops::i64_store(vm, 0, l55, 0u32, l53)?;
                                                ops::i64_store(vm, 0, l55, 8u32, l54)?;
                                                l56 = l55;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                l57 = s_i32_1;
                                                ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                                                ops::i32_store(vm, 0, l57, 4u32, 2i32)?;
                                                ops::i32_store(vm, 0, l57, 8u32, 2i32)?;
                                                ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                                                ops::i32_store(vm, 0, l57, 16u32, l52)?;
                                                ops::i32_store(vm, 0, l57, 20u32, l56)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l57, host)?;
                                            } else {
                                                l58 = 8i64;
                                                l59 = 0i64;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l60 = s_i32_1;
                                                ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                                ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l60, host)?;
                                                'blk_8: {
                                                    if s_i32_0 != 0 {
                                                        l61 = 47i64;
                                                        l62 = 0i64;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l63 = s_i32_1;
                                                        ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                                        ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                                        l64 = l63;
                                                        l65 = 98i64;
                                                        l66 = 0i64;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l67 = s_i32_1;
                                                        ops::i64_store(vm, 0, l67, 0u32, l65)?;
                                                        ops::i64_store(vm, 0, l67, 8u32, l66)?;
                                                        l68 = l67;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                        l69 = s_i32_1;
                                                        ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                                                        ops::i32_store(vm, 0, l69, 4u32, 2i32)?;
                                                        ops::i32_store(vm, 0, l69, 8u32, 2i32)?;
                                                        ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                                                        ops::i32_store(vm, 0, l69, 16u32, l64)?;
                                                        ops::i32_store(vm, 0, l69, 20u32, l68)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l69, host)?;
                                                    } else {
                                                        l70 = 9i64;
                                                        l71 = 0i64;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                        l72 = s_i32_1;
                                                        ops::i64_store(vm, 0, l72, 0u32, l70)?;
                                                        ops::i64_store(vm, 0, l72, 8u32, l71)?;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l72, host)?;
                                                        'blk_9: {
                                                            if s_i32_0 != 0 {
                                                                l73 = 47i64;
                                                                l74 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l75 = s_i32_1;
                                                                ops::i64_store(vm, 0, l75, 0u32, l73)?;
                                                                ops::i64_store(vm, 0, l75, 8u32, l74)?;
                                                                l76 = l75;
                                                                l77 = 116i64;
                                                                l78 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l79 = s_i32_1;
                                                                ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                                                ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                                                l80 = l79;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                l81 = s_i32_1;
                                                                ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                                                ops::i32_store(vm, 0, l81, 4u32, 2i32)?;
                                                                ops::i32_store(vm, 0, l81, 8u32, 2i32)?;
                                                                ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                                                ops::i32_store(vm, 0, l81, 16u32, l76)?;
                                                                ops::i32_store(vm, 0, l81, 20u32, l80)?;
                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l81, host)?;
                                                            } else {
                                                                l82 = 10i64;
                                                                l83 = 0i64;
                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                l84 = s_i32_1;
                                                                ops::i64_store(vm, 0, l84, 0u32, l82)?;
                                                                ops::i64_store(vm, 0, l84, 8u32, l83)?;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l84, host)?;
                                                                'blk_10: {
                                                                    if s_i32_0 != 0 {
                                                                        l85 = 47i64;
                                                                        l86 = 0i64;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l87 = s_i32_1;
                                                                        ops::i64_store(vm, 0, l87, 0u32, l85)?;
                                                                        ops::i64_store(vm, 0, l87, 8u32, l86)?;
                                                                        l88 = l87;
                                                                        l89 = 110i64;
                                                                        l90 = 0i64;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l91 = s_i32_1;
                                                                        ops::i64_store(vm, 0, l91, 0u32, l89)?;
                                                                        ops::i64_store(vm, 0, l91, 8u32, l90)?;
                                                                        l92 = l91;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                        l93 = s_i32_1;
                                                                        ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                                                        ops::i32_store(vm, 0, l93, 4u32, 2i32)?;
                                                                        ops::i32_store(vm, 0, l93, 8u32, 2i32)?;
                                                                        ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                                                        ops::i32_store(vm, 0, l93, 16u32, l88)?;
                                                                        ops::i32_store(vm, 0, l93, 20u32, l92)?;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l93, host)?;
                                                                    } else {
                                                                        l94 = 11i64;
                                                                        l95 = 0i64;
                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                        l96 = s_i32_1;
                                                                        ops::i64_store(vm, 0, l96, 0u32, l94)?;
                                                                        ops::i64_store(vm, 0, l96, 8u32, l95)?;
                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l96, host)?;
                                                                        'blk_11: {
                                                                            if s_i32_0 != 0 {
                                                                                l97 = 47i64;
                                                                                l98 = 0i64;
                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                l99 = s_i32_1;
                                                                                ops::i64_store(vm, 0, l99, 0u32, l97)?;
                                                                                ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                                                                l100 = l99;
                                                                                l101 = 118i64;
                                                                                l102 = 0i64;
                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                l103 = s_i32_1;
                                                                                ops::i64_store(vm, 0, l103, 0u32, l101)?;
                                                                                ops::i64_store(vm, 0, l103, 8u32, l102)?;
                                                                                l104 = l103;
                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                                l105 = s_i32_1;
                                                                                ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                                                                ops::i32_store(vm, 0, l105, 4u32, 2i32)?;
                                                                                ops::i32_store(vm, 0, l105, 8u32, 2i32)?;
                                                                                ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                                                                ops::i32_store(vm, 0, l105, 16u32, l100)?;
                                                                                ops::i32_store(vm, 0, l105, 20u32, l104)?;
                                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l105, host)?;
                                                                            } else {
                                                                                l106 = 12i64;
                                                                                l107 = 0i64;
                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                l108 = s_i32_1;
                                                                                ops::i64_store(vm, 0, l108, 0u32, l106)?;
                                                                                ops::i64_store(vm, 0, l108, 8u32, l107)?;
                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l108, host)?;
                                                                                'blk_12: {
                                                                                    if s_i32_0 != 0 {
                                                                                        l109 = 47i64;
                                                                                        l110 = 0i64;
                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                        l111 = s_i32_1;
                                                                                        ops::i64_store(vm, 0, l111, 0u32, l109)?;
                                                                                        ops::i64_store(vm, 0, l111, 8u32, l110)?;
                                                                                        l112 = l111;
                                                                                        l113 = 102i64;
                                                                                        l114 = 0i64;
                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                        l115 = s_i32_1;
                                                                                        ops::i64_store(vm, 0, l115, 0u32, l113)?;
                                                                                        ops::i64_store(vm, 0, l115, 8u32, l114)?;
                                                                                        l116 = l115;
                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                                        l117 = s_i32_1;
                                                                                        ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                                                                                        ops::i32_store(vm, 0, l117, 4u32, 2i32)?;
                                                                                        ops::i32_store(vm, 0, l117, 8u32, 2i32)?;
                                                                                        ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                                                                                        ops::i32_store(vm, 0, l117, 16u32, l112)?;
                                                                                        ops::i32_store(vm, 0, l117, 20u32, l116)?;
                                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l117, host)?;
                                                                                    } else {
                                                                                        l118 = 13i64;
                                                                                        l119 = 0i64;
                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                        l120 = s_i32_1;
                                                                                        ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                                                                        ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l120, host)?;
                                                                                        'blk_13: {
                                                                                            if s_i32_0 != 0 {
                                                                                                l121 = 47i64;
                                                                                                l122 = 0i64;
                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                l123 = s_i32_1;
                                                                                                ops::i64_store(vm, 0, l123, 0u32, l121)?;
                                                                                                ops::i64_store(vm, 0, l123, 8u32, l122)?;
                                                                                                l124 = l123;
                                                                                                l125 = 114i64;
                                                                                                l126 = 0i64;
                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                l127 = s_i32_1;
                                                                                                ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                                                                ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                                                                l128 = l127;
                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                                                l129 = s_i32_1;
                                                                                                ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                                                                ops::i32_store(vm, 0, l129, 4u32, 2i32)?;
                                                                                                ops::i32_store(vm, 0, l129, 8u32, 2i32)?;
                                                                                                ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                                                                ops::i32_store(vm, 0, l129, 16u32, l124)?;
                                                                                                ops::i32_store(vm, 0, l129, 20u32, l128)?;
                                                                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l129, host)?;
                                                                                            } else {
                                                                                                l130 = 32i64;
                                                                                                l131 = 0i64;
                                                                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                l132 = s_i32_1;
                                                                                                ops::i64_store(vm, 0, l132, 0u32, l130)?;
                                                                                                ops::i64_store(vm, 0, l132, 8u32, l131)?;
                                                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, l132, host)?;
                                                                                                'blk_14: {
                                                                                                    if s_i32_0 != 0 {
                                                                                                        s_i32_0 = 1i32;
                                                                                                    } else {
                                                                                                        l133 = 127i64;
                                                                                                        l134 = 0i64;
                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                        l135 = s_i32_1;
                                                                                                        ops::i64_store(vm, 0, l135, 0u32, l133)?;
                                                                                                        ops::i64_store(vm, 0, l135, 8u32, l134)?;
                                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l135, host)?;
                                                                                                        'blk_15: {
                                                                                                            if s_i32_0 != 0 {
                                                                                                                s_i32_0 = 1i32;
                                                                                                            } else {
                                                                                                                'blk_16: {
                                                                                                                    if l1 != 0 {
                                                                                                                        l136 = 126i64;
                                                                                                                        l137 = 0i64;
                                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                                        l138 = s_i32_1;
                                                                                                                        ops::i64_store(vm, 0, l138, 0u32, l136)?;
                                                                                                                        ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                                                                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l9, l138, host)?;
                                                                                                                    } else {
                                                                                                                        s_i32_0 = 0i32;
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                'blk_17: {
                                                                                                    if s_i32_0 != 0 {
                                                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l9, host)?;
                                                                                                        l139 = s_i32_0;
                                                                                                        l140 = 0i32;
                                                                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l139, 0u32)?;
                                                                                                        'blk_18: {
                                                                                                            if s_i32_0 != 0 {
                                                                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l139, 1u32)?;
                                                                                                            } else {
                                                                                                                s_i32_0 = l140;
                                                                                                            }
                                                                                                        }
                                                                                                        l141 = s_i32_0;
                                                                                                        l142 = 47i64;
                                                                                                        l143 = 0i64;
                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                        vm.deduct_1(host)?;
                                                                                                        l144 = s_i32_1;
                                                                                                        ops::i64_store(vm, 0, l144, 0u32, l142)?;
                                                                                                        ops::i64_store(vm, 0, l144, 8u32, l143)?;
                                                                                                        l145 = l144;
                                                                                                        l146 = 120i64;
                                                                                                        l147 = 0i64;
                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                                                                        l148 = s_i32_1;
                                                                                                        ops::i64_store(vm, 0, l148, 0u32, l146)?;
                                                                                                        ops::i64_store(vm, 0, l148, 8u32, l147)?;
                                                                                                        l149 = l148;
                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                                                                                                        l150 = s_i32_1;
                                                                                                        ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                                                                                                        ops::i32_store(vm, 0, l150, 4u32, 2i32)?;
                                                                                                        ops::i32_store(vm, 0, l150, 8u32, 2i32)?;
                                                                                                        ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                                                                                                        ops::i32_store(vm, 0, l150, 16u32, l145)?;
                                                                                                        ops::i32_store(vm, 0, l150, 20u32, l149)?;
                                                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l150, host)?;
                                                                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l141, host)?;
                                                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, s_i32_1, host)?;
                                                                                                    } else {
                                                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l3, l8, host)?;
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
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l151 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l151);
    }

    #[inline(never)]
    pub fn f_42be772b1084_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, s_i32_1, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 1i32, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 3i64), host)?;
    l9 = s_i32_0;
    l10 = 98i64;
    l11 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l12 = s_i32_1;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, l12, host)?;
    l13 = 34i64;
    l14 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l15 = s_i32_1;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, l8, host)?;
    l16 = 34i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l9, l18, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l19 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l19;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 9usize, __t0);
    }

    #[inline(never)]
    pub fn f_42be772b1084(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_42be772b1084_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6164643367b4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 0i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 2i64), host)?;
    l4 = s_i32_0;
    l5 = 34i64;
    l6 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l7 = s_i32_1;
    ops::i64_store(vm, 0, l7, 0u32, l5)?;
    ops::i64_store(vm, 0, l7, 8u32, l6)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l7, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l3, host)?;
    l8 = 34i64;
    l9 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_1;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l11 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t0);
    }

    #[inline(never)]
    pub fn f_6164643367b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6164643367b4_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8312988126a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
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
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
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
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
            l5 = l0;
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
            l16 = s_i32_0;
            l17 = 4i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l18 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l19 = s_i32_0;
                    l20 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store8(vm, 0, l21, 0u32, l18)?;
                    ops::i32_store(vm, 0, l21, 4u32, l19)?;
                    ops::i32_store8(vm, 0, l21, 8u32, l20)?;
                    s_i32_0 = l21;
                } else {
                    l22 = 0i32;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l22)?;
                    ops::i32_store(vm, 0, l28, 4u32, l26)?;
                    ops::i32_store8(vm, 0, l28, 8u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 8u32)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store8(vm, 0, l34, 0u32, l30)?;
                    ops::i32_store(vm, 0, l34, 4u32, l32)?;
                    ops::i32_store8(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l35);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l4, host)?;
            l37 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l37, s_i32_1) != 0 {
                    l38 = l0;
                    l39 = ops::i64_add(l4, 1i64);
                    s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
                    'blk_7: {
                        if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l40 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l38, l39, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store8(vm, 0, l42, 0u32, l40)?;
                            ops::i32_store(vm, 0, l42, 4u32, l41)?;
                            s_i32_0 = l42;
                        } else {
                            l43 = 0i32;
                            l44 = 0i64;
                            l45 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            l47 = l46;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store8(vm, 0, l48, 0u32, l43)?;
                            ops::i32_store(vm, 0, l48, 4u32, l47)?;
                            s_i32_0 = l48;
                        }
                    }
                    l49 = s_i32_0;
                    l50 = 4i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l49, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l51 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l49, 4u32)?;
                            l52 = s_i32_0;
                            l53 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store8(vm, 0, l54, 0u32, l51)?;
                            ops::i32_store(vm, 0, l54, 4u32, l52)?;
                            ops::i32_store8(vm, 0, l54, 8u32, l53)?;
                            s_i32_0 = l54;
                        } else {
                            l55 = 0i32;
                            l56 = 0i64;
                            l57 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l58 = s_i32_0;
                            ops::i64_store(vm, 0, l58, 0u32, l56)?;
                            ops::i64_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            l60 = l50;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store8(vm, 0, l61, 0u32, l55)?;
                            ops::i32_store(vm, 0, l61, 4u32, l59)?;
                            ops::i32_store8(vm, 0, l61, 8u32, l60)?;
                            s_i32_0 = l61;
                        }
                    }
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l63 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            l65 = l64;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 8u32)?;
                            l66 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store8(vm, 0, l67, 0u32, l63)?;
                            ops::i32_store(vm, 0, l67, 4u32, l65)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l68);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                    l69 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    l70 = s_i32_1;
                    l71 = l69;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
                    l72 = s_i32_1;
                    ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
                    ops::i32_store(vm, 0, l72, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l72, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l72, 16u32, l70)?;
                    ops::i32_store(vm, 0, l72, 20u32, l71)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l72, host)?;
                    vm.deduct_1(host)?;
                    l4 = ops::i64_add(l4, 2i64);
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                    'blk_10: {
                        if ops::i32_eq(l37, s_i32_1) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l73 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l74 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                                    l76 = l75;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 8u32)?;
                                    l77 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l78 = s_i32_0;
                                    ops::i32_store8(vm, 0, l78, 0u32, l74)?;
                                    ops::i32_store(vm, 0, l78, 4u32, l76)?;
                                    ops::i32_store8(vm, 0, l78, 8u32, l77)?;
                                    l79 = l78;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l79);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                            l80 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l80, 8u32)?;
                            l81 = s_i64_0;
                            l82 = l0;
                            l83 = l4;
                            l84 = l81;
                            'blk_12: {
                                if ops::i64_le_u(l83, l84) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l82, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l84, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    l85 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l82, l83, l84, host)?;
                                    l86 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i32_store8(vm, 0, l87, 0u32, l85)?;
                                    ops::i32_store(vm, 0, l87, 4u32, l86)?;
                                    s_i32_0 = l87;
                                } else {
                                    l88 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
                                    ops::i32_store(vm, 0, l89, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
                                    l90 = l89;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store8(vm, 0, l91, 0u32, l88)?;
                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                    s_i32_0 = l91;
                                }
                            }
                            l92 = s_i32_0;
                            l93 = 4i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l92, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    l94 = 1i32;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = ops::i32_load(vm, 0, l92, 4u32)?;
                                    l95 = s_i32_0;
                                    l96 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store8(vm, 0, l97, 0u32, l94)?;
                                    ops::i32_store(vm, 0, l97, 4u32, l95)?;
                                    ops::i32_store8(vm, 0, l97, 8u32, l96)?;
                                    s_i32_0 = l97;
                                } else {
                                    l98 = 0i32;
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                                    l100 = l99;
                                    l101 = l93;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store8(vm, 0, l102, 0u32, l98)?;
                                    ops::i32_store(vm, 0, l102, 4u32, l100)?;
                                    ops::i32_store8(vm, 0, l102, 8u32, l101)?;
                                    s_i32_0 = l102;
                                }
                            }
                            l103 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l103, 0u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l104 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                                    ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                                    l106 = l105;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l103, 8u32)?;
                                    l107 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l108 = s_i32_0;
                                    ops::i32_store8(vm, 0, l108, 0u32, l104)?;
                                    ops::i32_store(vm, 0, l108, 4u32, l106)?;
                                    ops::i32_store8(vm, 0, l108, 8u32, l107)?;
                                    l109 = l108;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l109);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                            l110 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l110, host)?;
                            l4 = l81;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            'blk_16: {
                                if ops::i32_eq(l37, s_i32_1) != 0 {
                                    l111 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l112 = s_i32_0;
                                    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
                                    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
                                    l113 = l112;
                                    l114 = 4i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l115 = s_i32_0;
                                    ops::i32_store8(vm, 0, l115, 0u32, l111)?;
                                    ops::i32_store(vm, 0, l115, 4u32, l113)?;
                                    ops::i32_store8(vm, 0, l115, 8u32, l114)?;
                                    l116 = l115;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l116);
                                } else {
                                    l117 = l36;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                    l118 = s_i32_1;
                                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                                    ops::i32_store(vm, 0, l118, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l118, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l118, 16u32, l117)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l118, host)?;
                                    l4 = ops::i64_add(l4, 1i64);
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
    l119 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l2, host)?;
    l120 = s_i32_0;
    l121 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l122 = s_i32_0;
    ops::i32_store8(vm, 0, l122, 0u32, l119)?;
    ops::i32_store(vm, 0, l122, 4u32, l120)?;
    ops::i32_store8(vm, 0, l122, 8u32, l121)?;
    l123 = l122;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l123);
    }

    #[inline(never)]
    pub fn f_43a1a9f97a84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_1;
            }
            l7 = l0;
            l8 = l6;
            l9 = l5;
            'blk_3: {
                if ops::i64_le_u(l8, l9) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l7, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l9, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l10 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l7, l8, l9, host)?;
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
            l18 = 2i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l19 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l20 = s_i32_0;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                    ops::i32_store(vm, 0, l22, 4u32, l20)?;
                    ops::i32_store8(vm, 0, l22, 8u32, l21)?;
                    s_i32_0 = l22;
                } else {
                    l23 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                    l25 = l24;
                    l26 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l23)?;
                    ops::i32_store(vm, 0, l27, 4u32, l25)?;
                    ops::i32_store8(vm, 0, l27, 8u32, l26)?;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l29 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    l31 = l30;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 8u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l29)?;
                    ops::i32_store(vm, 0, l33, 4u32, l31)?;
                    ops::i32_store8(vm, 0, l33, 8u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l35, host)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_7: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l36, host)?;
                    s_i64_0 = ops::i64_add(ops::i64_add(l1, s_i64_1), l2);
                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, l36, host)?;
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
            'blk_9: {
                if ops::i64_gt_u(s_i64_0, l1) != 0 {
                    s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
                    s_i64_0 = ops::i64_sub(s_i64_0, l1);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l37 = s_i64_0;
            'blk_10: {
                if ops::i64_lt_u(l37, 4i64) != 0 {
                    s_i64_0 = 4i64;
                } else {
                    s_i64_0 = l37;
                }
            }
            l38 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_11: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_12: {
                        if ops::i64_gt_u(l5, 1i64) != 0 {
                            s_i64_0 = ops::i64_sub(l5, 1i64);
                        } else {
                            s_i64_0 = 1i64;
                        }
                    }
                } else {
                    s_i64_0 = l5;
                }
            }
            l39 = s_i64_0;
            'blk_13: {
                if ops::i64_lt_u(ops::i64_add(l6, 1i64), l5) != 0 {
                    s_i64_0 = ops::i64_add(l6, 1i64);
                } else {
                    s_i64_0 = l5;
                }
            }
            l40 = s_i64_0;
            'blk_14: {
                'blk_15: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l40, l39)) != 0 {
                        break 'blk_14;
                    }
                    l41 = ops::i64_add(l40, 1i64);
                    l42 = l0;
                    l43 = l6;
                    l44 = l41;
                    'blk_16: {
                        if ops::i64_le_u(l43, l44) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l45 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l42, l43, l44, host)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                            ops::i32_store(vm, 0, l47, 4u32, l46)?;
                            s_i32_0 = l47;
                        } else {
                            l48 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l49 = s_i32_0;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            s_i32_0 = l51;
                        }
                    }
                    l52 = s_i32_0;
                    l53 = 2i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l54 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                            l55 = s_i32_0;
                            l56 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store8(vm, 0, l57, 0u32, l54)?;
                            ops::i32_store(vm, 0, l57, 4u32, l55)?;
                            ops::i32_store8(vm, 0, l57, 8u32, l56)?;
                            s_i32_0 = l57;
                        } else {
                            l58 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                            l60 = l59;
                            l61 = l53;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store8(vm, 0, l62, 0u32, l58)?;
                            ops::i32_store(vm, 0, l62, 4u32, l60)?;
                            ops::i32_store8(vm, 0, l62, 8u32, l61)?;
                            s_i32_0 = l62;
                        }
                    }
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                    'blk_19: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l64 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                            l66 = l65;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 8u32)?;
                            l67 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l68 = s_i32_0;
                            ops::i32_store8(vm, 0, l68, 0u32, l64)?;
                            ops::i32_store(vm, 0, l68, 4u32, l66)?;
                            ops::i32_store8(vm, 0, l68, 8u32, l67)?;
                            l69 = l68;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l69);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l70, host)?;
                    l71 = s_i32_0;
                    'blk_20: {
                        if ops::i64_eq(l41, l5) != 0 {
                            s_i64_0 = l2;
                        } else {
                            s_i64_0 = 0i64;
                        }
                    }
                    l72 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l71, host)?;
                    'blk_21: {
                        if ops::i64_le_u(ops::i64_add(s_i64_0, l72), l38) != 0 {
                            l40 = l41;
                        } else {
                            break 'blk_14;
                        }
                    }
                    continue 'blk_15;
                    break 'blk_15;
                }
            }
            l73 = l0;
            l74 = l6;
            l75 = l40;
            'blk_22: {
                if ops::i64_le_u(l74, l75) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l73, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l75, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    l76 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l73, l74, l75, host)?;
                    l77 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                    ops::i32_store(vm, 0, l78, 4u32, l77)?;
                    s_i32_0 = l78;
                } else {
                    l79 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l79)?;
                    ops::i32_store(vm, 0, l82, 4u32, l81)?;
                    s_i32_0 = l82;
                }
            }
            l83 = s_i32_0;
            l84 = 2i32;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    l85 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l83, 4u32)?;
                    l86 = s_i32_0;
                    l87 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store8(vm, 0, l88, 0u32, l85)?;
                    ops::i32_store(vm, 0, l88, 4u32, l86)?;
                    ops::i32_store8(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = l88;
                } else {
                    l89 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l90 = s_i32_0;
                    ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                    ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                    l91 = l90;
                    l92 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l93 = s_i32_0;
                    ops::i32_store8(vm, 0, l93, 0u32, l89)?;
                    ops::i32_store(vm, 0, l93, 4u32, l91)?;
                    ops::i32_store8(vm, 0, l93, 8u32, l92)?;
                    s_i32_0 = l93;
                }
            }
            l94 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l94, 0u32)?;
            'blk_25: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l95 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l96 = s_i32_0;
                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                    l97 = l96;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l94, 8u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store8(vm, 0, l99, 0u32, l95)?;
                    ops::i32_store(vm, 0, l99, 4u32, l97)?;
                    ops::i32_store8(vm, 0, l99, 8u32, l98)?;
                    l100 = l99;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l100);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l94, 4u32)?;
            l101 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l101, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l6 = l40;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l102 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l4, host)?;
    l103 = s_i32_0;
    l104 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l105 = s_i32_0;
    ops::i32_store8(vm, 0, l105, 0u32, l102)?;
    ops::i32_store(vm, 0, l105, 4u32, l103)?;
    ops::i32_store8(vm, 0, l105, 8u32, l104)?;
    l106 = l105;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l106);
    }

    #[inline(never)]
    pub fn f_bd88bfdab206(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_sub(l2, l1), host)?;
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
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    l11 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store8(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store(vm, 0, l14, 4u32, l13)?;
                    s_i32_0 = l14;
                }
            }
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l4, l16, host)?;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l4, host)?;
    l17 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_ec6a66a8d428(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    l6 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l6, l5)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l6, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_3: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l7, host)?;
                    s_i64_0 = ops::i64_add(ops::i64_add(l1, s_i64_1), l2);
                    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                    s_i32_0 = ops::i64_le_u(s_i64_0, s_i64_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, l7, host)?;
                    break 'blk_1;
                } else {
                }
            }
            s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
            'blk_5: {
                if ops::i64_gt_u(s_i64_0, l1) != 0 {
                    s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
                    s_i64_0 = ops::i64_sub(s_i64_0, l1);
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l8 = s_i64_0;
            'blk_6: {
                if ops::i64_lt_u(l8, 3i64) != 0 {
                    s_i64_0 = 3i64;
                } else {
                    s_i64_0 = l8;
                }
            }
            l9 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            'blk_7: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_8: {
                        if ops::i64_gt_u(l5, 1i64) != 0 {
                            s_i64_0 = ops::i64_sub(l5, 1i64);
                        } else {
                            s_i64_0 = 1i64;
                        }
                    }
                } else {
                    s_i64_0 = l5;
                }
            }
            l10 = s_i64_0;
            'blk_9: {
                if ops::i64_lt_u(ops::i64_add(l6, 1i64), l5) != 0 {
                    s_i64_0 = ops::i64_add(l6, 1i64);
                } else {
                    s_i64_0 = l5;
                }
            }
            l11 = s_i64_0;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l11, l10)) != 0 {
                        break 'blk_10;
                    }
                    l12 = ops::i64_add(l11, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l6, l12, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l13 = s_i32_0;
                    'blk_12: {
                        if ops::i64_eq(l12, l5) != 0 {
                            s_i64_0 = l2;
                        } else {
                            s_i64_0 = 0i64;
                        }
                    }
                    l14 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l13, host)?;
                    'blk_13: {
                        if ops::i64_le_u(ops::i64_add(s_i64_0, l14), l9) != 0 {
                            l11 = l12;
                        } else {
                            break 'blk_10;
                        }
                    }
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l6, l11, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l4, s_i32_1, host)?;
            l6 = l11;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l15 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_76c2d54a7215_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l5: i32 = 0i32;
        let mut l6: i64 = 0i64;
        let mut l7: i32 = 0i32;
        let mut l8: i32 = 0i32;
        let mut l9: i32 = 0i32;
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
        let mut l55: i32 = 0i32;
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
        let mut l66: i64 = 0i64;
        let mut l67: i64 = 0i64;
        let mut l68: i32 = 0i32;
        let mut l69: i32 = 0i32;
        let mut l70: i64 = 0i64;
        let mut l71: i64 = 0i64;
        let mut l72: i32 = 0i32;
        let mut l73: i32 = 0i32;
        let mut l74: i64 = 0i64;
        let mut l75: i64 = 0i64;
        let mut l76: i32 = 0i32;
        let mut l77: i32 = 0i32;
        let mut l78: i64 = 0i64;
        let mut l79: i64 = 0i64;
        let mut l80: i32 = 0i32;
        let mut l81: i32 = 0i32;
        let mut l82: i64 = 0i64;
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
        let mut l93: i32 = 0i32;
        let mut l94: i32 = 0i32;
        let mut l95: i32 = 0i32;
        let mut l96: i32 = 0i32;
        let mut l97: i32 = 0i32;
        let mut l98: i64 = 0i64;
        let mut l99: i32 = 0i32;
        let mut l100: i32 = 0i32;
        let mut l101: i64 = 0i64;
        let mut l102: i64 = 0i64;
        let mut l103: i32 = 0i32;
        let mut l104: i32 = 0i32;
        let mut l105: i64 = 0i64;
        let mut l106: i64 = 0i64;
        let mut l107: i32 = 0i32;
        let mut l108: i32 = 0i32;
        let mut l109: i64 = 0i64;
        let mut l110: i64 = 0i64;
        let mut l111: i32 = 0i32;
        let mut l112: i32 = 0i32;
        let mut l113: i64 = 0i64;
        let mut l114: i64 = 0i64;
        let mut l115: i32 = 0i32;
        let mut l116: i32 = 0i32;
        let mut l117: i64 = 0i64;
        let mut l118: i64 = 0i64;
        let mut l119: i32 = 0i32;
        let mut l120: i32 = 0i32;
        let mut l121: i64 = 0i64;
        let mut l122: i64 = 0i64;
        let mut l123: i32 = 0i32;
        let mut l124: i32 = 0i32;
        let mut l125: i64 = 0i64;
        let mut l126: i64 = 0i64;
        let mut l127: i32 = 0i32;
        let mut l128: i32 = 0i32;
        let mut l129: i32 = 0i32;
        let mut l130: i32 = 0i32;
        let mut l131: i32 = 0i32;
        let mut l132: i32 = 0i32;
        let mut l133: i64 = 0i64;
        let mut l134: i64 = 0i64;
        let mut l135: i32 = 0i32;
        let mut l136: i32 = 0i32;
        let mut l137: i32 = 0i32;
        let mut l138: i32 = 0i32;
        let mut l139: i32 = 0i32;
        let mut l140: i32 = 0i32;
        let mut l141: i32 = 0i32;
        let mut l142: i32 = 0i32;
        let mut l143: i64 = 0i64;
        let mut l144: i64 = 0i64;
        let mut l145: i32 = 0i32;
        let mut l146: i64 = 0i64;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i32 = 0i32;
        let mut l150: i64 = 0i64;
        let mut l151: i32 = 0i32;
        let mut l152: i32 = 0i32;
        let mut l153: i32 = 0i32;
        let mut l154: i64 = 0i64;
        let mut l155: i64 = 0i64;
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
        let mut l171: i64 = 0i64;
        let mut l172: i64 = 0i64;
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
        let mut l184: i64 = 0i64;
        let mut l185: i32 = 0i32;
        let mut l186: i32 = 0i32;
        let mut l187: i64 = 0i64;
        let mut l188: i64 = 0i64;
        let mut l189: i32 = 0i32;
        let mut l190: i32 = 0i32;
        let mut l191: i64 = 0i64;
        let mut l192: i64 = 0i64;
        let mut l193: i32 = 0i32;
        let mut l194: i32 = 0i32;
        let mut l195: i64 = 0i64;
        let mut l196: i64 = 0i64;
        let mut l197: i32 = 0i32;
        let mut l198: i32 = 0i32;
        let mut l199: i64 = 0i64;
        let mut l200: i64 = 0i64;
        let mut l201: i32 = 0i32;
        let mut l202: i32 = 0i32;
        let mut l203: i64 = 0i64;
        let mut l204: i64 = 0i64;
        let mut l205: i32 = 0i32;
        let mut l206: i32 = 0i32;
        let mut l207: i64 = 0i64;
        let mut l208: i64 = 0i64;
        let mut l209: i32 = 0i32;
        let mut l210: i32 = 0i32;
        let mut l211: i64 = 0i64;
        let mut l212: i64 = 0i64;
        let mut l213: i32 = 0i32;
        let mut l214: i32 = 0i32;
        let mut l215: i32 = 0i32;
        let mut l216: i32 = 0i32;
        let mut l217: i32 = 0i32;
        let mut l218: i32 = 0i32;
        let mut l219: i32 = 0i32;
        let mut l220: i32 = 0i32;
        let mut l221: i64 = 0i64;
        let mut l222: i64 = 0i64;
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
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
        l5 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
        l6 = ops::i64_extend_i32_u(s_i32_0);
        'blk_1: {
            if ops::i64_eq(l6, 0i64) != 0 {
                l7 = l0;
                l8 = l4;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                l9 = s_i32_0;
                ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                ops::i32_store(vm, 0, l9, 4u32, 2i32)?;
                ops::i32_store(vm, 0, l9, 8u32, 2i32)?;
                ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l9, 16u32, l7)?;
                ops::i32_store(vm, 0, l9, 20u32, l8)?;
                l10 = l9;
                vm.set_mapped_i32(g_map, 0usize, l5)?;
                let __t0 = l10;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
            } else {
            }
        }
        'blk_2: {
            if ops::i64_eq(l6, 1i64) != 0 {
                l11 = l1;
                l12 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                'blk_3: {
                    if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l13 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
                        l14 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l15 = s_i32_0;
                        ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                        ops::i32_store(vm, 0, l15, 4u32, l14)?;
                        s_i32_0 = l15;
                    } else {
                        l16 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l17 = s_i32_0;
                        ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                        ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                        l18 = l17;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                        ops::i32_store(vm, 0, l19, 4u32, l18)?;
                        s_i32_0 = l19;
                    }
                }
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                        l21 = s_i32_0;
                        l22 = l0;
                        l23 = l21;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                        l24 = s_i32_0;
                        ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                        ops::i32_store(vm, 0, l24, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l24, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l24, 16u32, l22)?;
                        ops::i32_store(vm, 0, l24, 20u32, l23)?;
                        l25 = l24;
                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                        let __t1 = l25;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t1);
                    } else {
                        l26 = l0;
                        l27 = l4;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                        l28 = s_i32_0;
                        ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                        ops::i32_store(vm, 0, l28, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l28, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l28, 16u32, l26)?;
                        ops::i32_store(vm, 0, l28, 20u32, l27)?;
                        l29 = l28;
                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                        let __t2 = l29;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t2);
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_5: {
            if ops::i64_eq(l6, 2i64) != 0 {
                l30 = l1;
                l31 = 0i64;
                s_i32_1 = ops::i32_load(vm, 0, l30, 4u32)?;
                'blk_6: {
                    if ops::i64_lt_u(l31, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l32 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l30, l31, host)?;
                        l33 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store8(vm, 0, l34, 0u32, l32)?;
                        ops::i32_store(vm, 0, l34, 4u32, l33)?;
                        s_i32_0 = l34;
                    } else {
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
                        s_i32_0 = l38;
                    }
                }
                l39 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                        l40 = s_i32_0;
                        s_i32_0 = l40;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l41 = s_i32_0;
                        ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                        ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                        s_i32_0 = l41;
                    }
                }
                l42 = s_i32_0;
                l43 = l1;
                l44 = 1i64;
                s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                'blk_8: {
                    if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        l45 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l43, l44, host)?;
                        l46 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l47 = s_i32_0;
                        ops::i32_store8(vm, 0, l47, 0u32, l45)?;
                        ops::i32_store(vm, 0, l47, 4u32, l46)?;
                        s_i32_0 = l47;
                    } else {
                        l48 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l49 = s_i32_0;
                        ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                        ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                        l50 = l49;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                        l51 = s_i32_0;
                        ops::i32_store8(vm, 0, l51, 0u32, l48)?;
                        ops::i32_store(vm, 0, l51, 4u32, l50)?;
                        s_i32_0 = l51;
                    }
                }
                l52 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                        l53 = s_i32_0;
                        s_i32_0 = l53;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l54 = s_i32_0;
                        ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                        ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                        vm.deduct_1(host)?;
                        ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                        s_i32_0 = l54;
                    }
                }
                l55 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l0, host)?;
                s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l42, host)?;
                vm.deduct_1(host)?;
                s_i64_2 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l55, host)?;
                l56 = ops::i64_add(ops::i64_add(ops::i64_add(ops::i64_add(s_i64_0, 7i64), s_i64_1), ops::i64_add(1i64, s_i64_2)), l3);
                s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                'blk_10: {
                    if ops::i64_le_u(l56, s_i64_1) != 0 {
                        l57 = l0;
                        l58 = 99i64;
                        l59 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l60 = s_i32_0;
                        ops::i64_store(vm, 0, l60, 0u32, l58)?;
                        ops::i64_store(vm, 0, l60, 8u32, l59)?;
                        l61 = l60;
                        l62 = 111i64;
                        l63 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l64 = s_i32_0;
                        ops::i64_store(vm, 0, l64, 0u32, l62)?;
                        ops::i64_store(vm, 0, l64, 8u32, l63)?;
                        l65 = l64;
                        l66 = 110i64;
                        l67 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l68 = s_i32_0;
                        ops::i64_store(vm, 0, l68, 0u32, l66)?;
                        ops::i64_store(vm, 0, l68, 8u32, l67)?;
                        l69 = l68;
                        l70 = 99i64;
                        l71 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l72 = s_i32_0;
                        ops::i64_store(vm, 0, l72, 0u32, l70)?;
                        ops::i64_store(vm, 0, l72, 8u32, l71)?;
                        l73 = l72;
                        l74 = 97i64;
                        l75 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l76 = s_i32_0;
                        ops::i64_store(vm, 0, l76, 0u32, l74)?;
                        ops::i64_store(vm, 0, l76, 8u32, l75)?;
                        l77 = l76;
                        l78 = 116i64;
                        l79 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l80 = s_i32_0;
                        ops::i64_store(vm, 0, l80, 0u32, l78)?;
                        ops::i64_store(vm, 0, l80, 8u32, l79)?;
                        l81 = l80;
                        l82 = 32i64;
                        l83 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l84 = s_i32_0;
                        ops::i64_store(vm, 0, l84, 0u32, l82)?;
                        ops::i64_store(vm, 0, l84, 8u32, l83)?;
                        l85 = l84;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                        l86 = s_i32_0;
                        ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                        ops::i32_store(vm, 0, l86, 4u32, 7i32)?;
                        ops::i32_store(vm, 0, l86, 8u32, 7i32)?;
                        ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l86, 16u32, l61)?;
                        ops::i32_store(vm, 0, l86, 20u32, l65)?;
                        ops::i32_store(vm, 0, l86, 24u32, l69)?;
                        ops::i32_store(vm, 0, l86, 28u32, l73)?;
                        ops::i32_store(vm, 0, l86, 32u32, l77)?;
                        ops::i32_store(vm, 0, l86, 36u32, l81)?;
                        ops::i32_store(vm, 0, l86, 40u32, l85)?;
                        l87 = l86;
                        l88 = l42;
                        l89 = 32i64;
                        l90 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                        l91 = s_i32_0;
                        ops::i64_store(vm, 0, l91, 0u32, l89)?;
                        ops::i64_store(vm, 0, l91, 8u32, l90)?;
                        l92 = l91;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                        l93 = s_i32_0;
                        ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                        ops::i32_store(vm, 0, l93, 4u32, 1i32)?;
                        ops::i32_store(vm, 0, l93, 8u32, 1i32)?;
                        ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l93, 16u32, l92)?;
                        l94 = l93;
                        l95 = l55;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 36i32, host)?;
                        l96 = s_i32_0;
                        ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                        ops::i32_store(vm, 0, l96, 4u32, 5i32)?;
                        ops::i32_store(vm, 0, l96, 8u32, 5i32)?;
                        ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l96, 16u32, l57)?;
                        ops::i32_store(vm, 0, l96, 20u32, l87)?;
                        ops::i32_store(vm, 0, l96, 24u32, l88)?;
                        ops::i32_store(vm, 0, l96, 28u32, l94)?;
                        ops::i32_store(vm, 0, l96, 32u32, l95)?;
                        l97 = l96;
                        vm.set_mapped_i32(g_map, 0usize, l5)?;
                        let __t3 = l97;
                        return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t3);
                    } else {
                    }
                }
                l98 = ops::i64_add(l2, 4i64);
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l98, host)?;
                l99 = s_i32_0;
                l100 = l0;
                l101 = 99i64;
                l102 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l103 = s_i32_0;
                ops::i64_store(vm, 0, l103, 0u32, l101)?;
                vm.deduct_1(host)?;
                ops::i64_store(vm, 0, l103, 8u32, l102)?;
                l104 = l103;
                l105 = 111i64;
                l106 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l107 = s_i32_0;
                ops::i64_store(vm, 0, l107, 0u32, l105)?;
                ops::i64_store(vm, 0, l107, 8u32, l106)?;
                l108 = l107;
                l109 = 110i64;
                l110 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l111 = s_i32_0;
                ops::i64_store(vm, 0, l111, 0u32, l109)?;
                ops::i64_store(vm, 0, l111, 8u32, l110)?;
                l112 = l111;
                l113 = 99i64;
                l114 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l115 = s_i32_0;
                ops::i64_store(vm, 0, l115, 0u32, l113)?;
                ops::i64_store(vm, 0, l115, 8u32, l114)?;
                l116 = l115;
                l117 = 97i64;
                l118 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l119 = s_i32_0;
                ops::i64_store(vm, 0, l119, 0u32, l117)?;
                ops::i64_store(vm, 0, l119, 8u32, l118)?;
                l120 = l119;
                l121 = 116i64;
                l122 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l123 = s_i32_0;
                ops::i64_store(vm, 0, l123, 0u32, l121)?;
                ops::i64_store(vm, 0, l123, 8u32, l122)?;
                l124 = l123;
                l125 = 10i64;
                l126 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l127 = s_i32_0;
                ops::i64_store(vm, 0, l127, 0u32, l125)?;
                ops::i64_store(vm, 0, l127, 8u32, l126)?;
                l128 = l127;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                l129 = s_i32_0;
                ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                ops::i32_store(vm, 0, l129, 4u32, 7i32)?;
                ops::i32_store(vm, 0, l129, 8u32, 7i32)?;
                ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l129, 16u32, l104)?;
                ops::i32_store(vm, 0, l129, 20u32, l108)?;
                ops::i32_store(vm, 0, l129, 24u32, l112)?;
                ops::i32_store(vm, 0, l129, 28u32, l116)?;
                ops::i32_store(vm, 0, l129, 32u32, l120)?;
                ops::i32_store(vm, 0, l129, 36u32, l124)?;
                ops::i32_store(vm, 0, l129, 40u32, l128)?;
                l130 = l129;
                l131 = l99;
                l132 = l42;
                l133 = 10i64;
                l134 = 0i64;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l135 = s_i32_0;
                ops::i64_store(vm, 0, l135, 0u32, l133)?;
                ops::i64_store(vm, 0, l135, 8u32, l134)?;
                l136 = l135;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                l137 = s_i32_0;
                ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                ops::i32_store(vm, 0, l137, 4u32, 1i32)?;
                ops::i32_store(vm, 0, l137, 8u32, 1i32)?;
                ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l137, 16u32, l136)?;
                l138 = l137;
                l139 = l99;
                l140 = l55;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                l141 = s_i32_0;
                ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                ops::i32_store(vm, 0, l141, 4u32, 7i32)?;
                ops::i32_store(vm, 0, l141, 8u32, 7i32)?;
                ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                ops::i32_store(vm, 0, l141, 16u32, l100)?;
                ops::i32_store(vm, 0, l141, 20u32, l130)?;
                ops::i32_store(vm, 0, l141, 24u32, l131)?;
                ops::i32_store(vm, 0, l141, 28u32, l132)?;
                ops::i32_store(vm, 0, l141, 32u32, l138)?;
                ops::i32_store(vm, 0, l141, 36u32, l139)?;
                ops::i32_store(vm, 0, l141, 40u32, l140)?;
                l142 = l141;
                vm.set_mapped_i32(g_map, 0usize, l5)?;
                let __t4 = l142;
                return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t4);
            } else {
            }
        }
        l143 = l6;
        l144 = 2i64;
        'blk_11: {
            if ops::i64_eq(l144, 0i64) != 0 {
                l145 = 0i32;
                l146 = 0i64;
                l147 = 1i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                l148 = s_i32_0;
                ops::i32_store8(vm, 0, l148, 0u32, l145)?;
                ops::i64_store(vm, 0, l148, 8u32, l146)?;
                ops::i32_store8(vm, 0, l148, 16u32, l147)?;
                s_i32_0 = l148;
            } else {
                l149 = 1i32;
                s_i64_0 = ops::i64_div_u(l143, l144)?;
                l150 = s_i64_0;
                l151 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
                l152 = s_i32_0;
                ops::i32_store8(vm, 0, l152, 0u32, l149)?;
                ops::i64_store(vm, 0, l152, 8u32, l150)?;
                ops::i32_store8(vm, 0, l152, 16u32, l151)?;
                s_i32_0 = l152;
            }
        }
        l153 = s_i32_0;
        l154 = 1i64;
        vm.deduct_1(host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l153, 0u32)?;
        'blk_12: {
            if s_i32_0 != 0 {
                s_i64_0 = ops::i64_load(vm, 0, l153, 8u32)?;
            } else {
                s_i64_0 = l154;
            }
        }
        l155 = s_i64_0;
        l156 = l1;
        l157 = 0i64;
        l158 = l155;
        'blk_13: {
            if ops::i64_le_u(l157, l158) != 0 {
                s_i32_1 = ops::i32_load(vm, 0, l156, 4u32)?;
                s_i32_0 = ops::i64_le_u(l158, ops::i64_extend_i32_u(s_i32_1));
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_14: {
            if s_i32_0 != 0 {
                l159 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l156, l157, l158, host)?;
                l160 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                l161 = s_i32_0;
                ops::i32_store8(vm, 0, l161, 0u32, l159)?;
                ops::i32_store(vm, 0, l161, 4u32, l160)?;
                s_i32_0 = l161;
            } else {
                l162 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l163 = s_i32_0;
                ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                l164 = l163;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                l165 = s_i32_0;
                ops::i32_store8(vm, 0, l165, 0u32, l162)?;
                ops::i32_store(vm, 0, l165, 4u32, l164)?;
                s_i32_0 = l165;
            }
        }
        l166 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l167 = s_i32_0;
        ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
        ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
        ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
        ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
        l168 = l167;
        s_i32_0 = ops::i32_load8_u(vm, 0, l166, 0u32)?;
        'blk_15: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l166, 4u32)?;
            } else {
                s_i32_0 = l168;
            }
        }
        l169 = s_i32_0;
        l170 = l1;
        l171 = l155;
        l172 = l6;
        'blk_16: {
            if ops::i64_le_u(l171, l172) != 0 {
                s_i32_1 = ops::i32_load(vm, 0, l170, 4u32)?;
                s_i32_0 = ops::i64_le_u(l172, ops::i64_extend_i32_u(s_i32_1));
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_17: {
            if s_i32_0 != 0 {
                l173 = 1i32;
                s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l170, l171, l172, host)?;
                l174 = s_i32_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                l175 = s_i32_0;
                ops::i32_store8(vm, 0, l175, 0u32, l173)?;
                ops::i32_store(vm, 0, l175, 4u32, l174)?;
                s_i32_0 = l175;
            } else {
                l176 = 0i32;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l177 = s_i32_0;
                ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
                ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
                ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
                ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
                l178 = l177;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                l179 = s_i32_0;
                ops::i32_store8(vm, 0, l179, 0u32, l176)?;
                ops::i32_store(vm, 0, l179, 4u32, l178)?;
                s_i32_0 = l179;
            }
        }
        l180 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l181 = s_i32_0;
        ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
        ops::i32_store(vm, 0, l181, 4u32, 0i32)?;
        ops::i32_store(vm, 0, l181, 8u32, 0i32)?;
        ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
        l182 = l181;
        s_i32_0 = ops::i32_load8_u(vm, 0, l180, 0u32)?;
        'blk_18: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l180, 4u32)?;
            } else {
                s_i32_0 = l182;
            }
        }
        l183 = s_i32_0;
        l184 = ops::i64_add(l2, 4i64);
        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l184, host)?;
        l185 = s_i32_0;
        l186 = l0;
        l187 = 99i64;
        l188 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l189 = s_i32_0;
        ops::i64_store(vm, 0, l189, 0u32, l187)?;
        ops::i64_store(vm, 0, l189, 8u32, l188)?;
        l190 = l189;
        l191 = 111i64;
        l192 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l193 = s_i32_0;
        ops::i64_store(vm, 0, l193, 0u32, l191)?;
        ops::i64_store(vm, 0, l193, 8u32, l192)?;
        l194 = l193;
        l195 = 110i64;
        l196 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l197 = s_i32_0;
        ops::i64_store(vm, 0, l197, 0u32, l195)?;
        ops::i64_store(vm, 0, l197, 8u32, l196)?;
        l198 = l197;
        l199 = 99i64;
        l200 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l201 = s_i32_0;
        ops::i64_store(vm, 0, l201, 0u32, l199)?;
        ops::i64_store(vm, 0, l201, 8u32, l200)?;
        l202 = l201;
        l203 = 97i64;
        l204 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l205 = s_i32_0;
        ops::i64_store(vm, 0, l205, 0u32, l203)?;
        ops::i64_store(vm, 0, l205, 8u32, l204)?;
        l206 = l205;
        l207 = 116i64;
        l208 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l209 = s_i32_0;
        ops::i64_store(vm, 0, l209, 0u32, l207)?;
        ops::i64_store(vm, 0, l209, 8u32, l208)?;
        l210 = l209;
        l211 = 10i64;
        l212 = 0i64;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l213 = s_i32_0;
        ops::i64_store(vm, 0, l213, 0u32, l211)?;
        ops::i64_store(vm, 0, l213, 8u32, l212)?;
        l214 = l213;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
        l215 = s_i32_0;
        ops::i32_store(vm, 0, l215, 0u32, ops::i32_add(l215, 16i32))?;
        ops::i32_store(vm, 0, l215, 4u32, 7i32)?;
        ops::i32_store(vm, 0, l215, 8u32, 7i32)?;
        ops::i32_store(vm, 0, l215, 12u32, 1i32)?;
        ops::i32_store(vm, 0, l215, 16u32, l190)?;
        ops::i32_store(vm, 0, l215, 20u32, l194)?;
        ops::i32_store(vm, 0, l215, 24u32, l198)?;
        ops::i32_store(vm, 0, l215, 28u32, l202)?;
        ops::i32_store(vm, 0, l215, 32u32, l206)?;
        ops::i32_store(vm, 0, l215, 36u32, l210)?;
        ops::i32_store(vm, 0, l215, 40u32, l214)?;
        l216 = l215;
        l217 = l185;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
        l218 = s_i32_0;
        ops::i32_store(vm, 0, l218, 0u32, ops::i32_add(l218, 16i32))?;
        ops::i32_store(vm, 0, l218, 4u32, 3i32)?;
        ops::i32_store(vm, 0, l218, 8u32, 3i32)?;
        ops::i32_store(vm, 0, l218, 12u32, 1i32)?;
        ops::i32_store(vm, 0, l218, 16u32, l186)?;
        ops::i32_store(vm, 0, l218, 20u32, l216)?;
        ops::i32_store(vm, 0, l218, 24u32, l217)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l218, host)?;
        vm.enter_call()?;
        let __call_res = Self::f_76c2d54a7215(vm, dispatch, g_map, c_map, s_i32_0, l169, l184, 0i64, l4, host);
        vm.exit_call();
        s_i32_0 = __call_res?;
        l219 = s_i32_0;
        l220 = l219;
        l221 = 10i64;
        l222 = 0i64;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
        l223 = s_i32_0;
        ops::i64_store(vm, 0, l223, 0u32, l221)?;
        ops::i64_store(vm, 0, l223, 8u32, l222)?;
        l224 = l223;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
        l225 = s_i32_0;
        ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
        ops::i32_store(vm, 0, l225, 4u32, 1i32)?;
        ops::i32_store(vm, 0, l225, 8u32, 1i32)?;
        ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
        ops::i32_store(vm, 0, l225, 16u32, l224)?;
        l226 = l225;
        l227 = l185;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
        l228 = s_i32_0;
        ops::i32_store(vm, 0, l228, 0u32, ops::i32_add(l228, 16i32))?;
        ops::i32_store(vm, 0, l228, 4u32, 3i32)?;
        ops::i32_store(vm, 0, l228, 8u32, 3i32)?;
        ops::i32_store(vm, 0, l228, 12u32, 1i32)?;
        ops::i32_store(vm, 0, l228, 16u32, l220)?;
        ops::i32_store(vm, 0, l228, 20u32, l226)?;
        ops::i32_store(vm, 0, l228, 24u32, l227)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l228, host)?;
        l229 = s_i32_0;
        l230 = l183;
        l231 = l184;
        l232 = l3;
        l233 = l4;
        vm.set_mapped_i32(g_map, 0usize, l5)?;
        let __t5 = l229;
        let __t6 = l230;
        let __t7 = l231;
        let __t8 = l232;
        let __t9 = l233;
        l0 = __t5;
        l1 = __t6;
        l2 = __t7;
        l3 = __t8;
        l4 = __t9;
        continue 'self_tail;
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_76c2d54a7215(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_76c2d54a7215_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_86c1ecb8b287(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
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
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l5, host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l7 = s_i64_0;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    'blk_1: {
        if ops::i64_le_u(ops::i64_add(ops::i64_add(l7, l6), l3), s_i64_1) != 0 {
            l8 = 1i32;
            l9 = l0;
            l10 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l9)?;
            ops::i32_store(vm, 0, l11, 20u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
            l12 = s_i32_0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l8)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = ops::i64_add(l2, 4i64);
    'blk_2: {
        if ops::i64_gt_u(l7, l2) != 0 {
            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
            s_i32_0 = ops::i64_le_u(ops::i64_add(ops::i64_add(l16, l6), l3), s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            l18 = l0;
            l19 = 10i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l16, host)?;
            l25 = s_i32_0;
            l26 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l18)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l25)?;
            ops::i32_store(vm, 0, l27, 28u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l27, host)?;
            l28 = s_i32_0;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l17)?;
            ops::i32_store(vm, 0, l30, 4u32, l28)?;
            ops::i32_store8(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_4: {
        if ops::i64_le_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l32 = 1i32;
            l33 = l0;
            l34 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l33)?;
            ops::i32_store(vm, 0, l35, 20u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l35, host)?;
            l36 = s_i32_0;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l38 = s_i32_0;
            ops::i32_store8(vm, 0, l38, 0u32, l32)?;
            ops::i32_store(vm, 0, l38, 4u32, l36)?;
            ops::i32_store8(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l39);
        } else {
        }
    }
    l40 = l0;
    l41 = l2;
    'blk_5: {
        if ops::i64_gt_u(l7, l2) != 0 {
            l42 = l40;
            l43 = 10i64;
            vm.deduct_1(host)?;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l47, 16u32, l46)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l16, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l50, 16u32, l42)?;
            ops::i32_store(vm, 0, l50, 20u32, l48)?;
            ops::i32_store(vm, 0, l50, 24u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l50, host)?;
            l40 = s_i32_0;
            l41 = l16;
        } else {
        }
    }
    l51 = ops::i64_add(l41, 16i64);
    vm.deduct_1(host)?;
    'blk_6: {
        if ops::i64_gt_u(l51, 52i64) != 0 {
            s_i64_0 = 52i64;
        } else {
            s_i64_0 = l51;
        }
    }
    l52 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 7usize, l1, l52, l3, host)?;
    l53 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l54 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = ops::i32_load8_u(vm, 0, l53, 8u32)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l58 = s_i32_0;
            ops::i32_store8(vm, 0, l58, 0u32, l54)?;
            ops::i32_store(vm, 0, l58, 4u32, l56)?;
            ops::i32_store8(vm, 0, l58, 8u32, l57)?;
            l59 = l58;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l59);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
    l60 = s_i32_0;
    l61 = 1i32;
    l62 = 98i64;
    l63 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l64 = s_i32_4;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    l65 = l64;
    l66 = 34i64;
    l67 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l68 = s_i32_4;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    l69 = l68;
    l70 = 34i64;
    l71 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l72 = s_i32_4;
    ops::i64_store(vm, 0, l72, 0u32, l70)?;
    ops::i64_store(vm, 0, l72, 8u32, l71)?;
    l73 = l72;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l74 = s_i32_4;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l74, 16u32, l65)?;
    ops::i32_store(vm, 0, l74, 20u32, l69)?;
    ops::i32_store(vm, 0, l74, 24u32, l73)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 8usize, l40, l60, l41, l3, l74, host)?;
    l75 = s_i32_0;
    l76 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l77 = s_i32_0;
    ops::i32_store8(vm, 0, l77, 0u32, l61)?;
    ops::i32_store(vm, 0, l77, 4u32, l75)?;
    ops::i32_store8(vm, 0, l77, 8u32, l76)?;
    l78 = l77;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l78);
    }

    #[inline(never)]
    pub fn f_e05412ae9e55(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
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
    let mut l49: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l5 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l5, host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l0, host)?;
    l7 = s_i64_0;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    'blk_1: {
        if ops::i64_le_u(ops::i64_add(ops::i64_add(l7, l6), l3), s_i64_1) != 0 {
            l8 = 1i32;
            l9 = l0;
            l10 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l11, 16u32, l9)?;
            ops::i32_store(vm, 0, l11, 20u32, l10)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
            l12 = s_i32_0;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l8)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = ops::i64_add(l2, 4i64);
    'blk_2: {
        if ops::i64_gt_u(l7, l2) != 0 {
            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
            s_i32_0 = ops::i64_le_u(ops::i64_add(ops::i64_add(l16, l6), l3), s_i64_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            l18 = l0;
            l19 = 10i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l23, 16u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l16, host)?;
            l25 = s_i32_0;
            l26 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l27, 16u32, l18)?;
            ops::i32_store(vm, 0, l27, 20u32, l24)?;
            ops::i32_store(vm, 0, l27, 24u32, l25)?;
            ops::i32_store(vm, 0, l27, 28u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l27, host)?;
            l28 = s_i32_0;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l17)?;
            ops::i32_store(vm, 0, l30, 4u32, l28)?;
            ops::i32_store8(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l31);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 8u32)?;
            l36 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l33)?;
            ops::i32_store(vm, 0, l37, 4u32, l35)?;
            ops::i32_store8(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l38);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
    l39 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
    'blk_5: {
        if ops::i64_le_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l40 = 1i32;
            l41 = l0;
            l42 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l43 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l43, 16u32, l41)?;
            ops::i32_store(vm, 0, l43, 20u32, l42)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l43, host)?;
            l44 = s_i32_0;
            l45 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l40)?;
            ops::i32_store(vm, 0, l46, 4u32, l44)?;
            ops::i32_store8(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l47);
        } else {
        }
    }
    l48 = l0;
    l49 = l2;
    'blk_6: {
        if ops::i64_gt_u(l7, l2) != 0 {
            l50 = l48;
            l51 = 10i64;
            vm.deduct_1(host)?;
            l52 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l55, 16u32, l54)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l16, host)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l58, 16u32, l50)?;
            ops::i32_store(vm, 0, l58, 20u32, l56)?;
            ops::i32_store(vm, 0, l58, 24u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l58, host)?;
            l48 = s_i32_0;
            l49 = l16;
        } else {
        }
    }
    l59 = ops::i64_add(l49, 16i64);
    vm.deduct_1(host)?;
    'blk_7: {
        if ops::i64_gt_u(l59, 52i64) != 0 {
            s_i64_0 = 52i64;
        } else {
            s_i64_0 = l59;
        }
    }
    l60 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l39, l60, l3, host)?;
    l61 = s_i32_0;
    l62 = 1i32;
    l63 = 34i64;
    l64 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l65 = s_i32_4;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    l66 = l65;
    l67 = 34i64;
    l68 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l69 = s_i32_4;
    ops::i64_store(vm, 0, l69, 0u32, l67)?;
    ops::i64_store(vm, 0, l69, 8u32, l68)?;
    l70 = l69;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l71 = s_i32_4;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l71, 16u32, l66)?;
    ops::i32_store(vm, 0, l71, 20u32, l70)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i64_i32_ret_i32(vm, c_map, 9usize, l48, l61, l49, l3, l71, host)?;
    l72 = s_i32_0;
    l73 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l74 = s_i32_0;
    ops::i32_store8(vm, 0, l74, 0u32, l62)?;
    ops::i32_store(vm, 0, l74, 4u32, l72)?;
    ops::i32_store8(vm, 0, l74, 8u32, l73)?;
    l75 = l74;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l75);
    }

    #[inline(never)]
    pub fn f_f369aa3474dc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l3 = ops::i64_sub(l3, 1i64);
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
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, l19, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l20)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_0 = l22;
        } else {
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l23)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l28 = s_i32_0;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l29;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            s_i32_0 = l30;
        }
    }
    l31 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
    }

    #[inline(never)]
    pub fn f_f369aa3474dc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f369aa3474dc_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_69ad589d18fe_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l17: i32 = 0i32;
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
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_1;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l4 = ops::i64_add(l4, 1i64);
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
    l18 = l2;
    l19 = l4;
    l20 = l3;
    'blk_6: {
        if ops::i64_le_u(l19, l20) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            s_i32_0 = ops::i64_le_u(l20, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l18, l19, l20, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            s_i32_0 = l23;
        } else {
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l24)?;
            ops::i32_store(vm, 0, l27, 4u32, l26)?;
            s_i32_0 = l27;
        }
    }
    l28 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
            l29 = s_i32_0;
            l30 = l29;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l30;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
    }

    #[inline(never)]
    pub fn f_69ad589d18fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_69ad589d18fe_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7f6170c98bf9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 8i64, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                        break 'blk_3;
                    }
                    l6 = l2;
                    l7 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_5: {
                        if ops::i64_lt_u(l7, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l8 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l10 = s_i32_0;
                            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                            ops::i32_store(vm, 0, l10, 4u32, l9)?;
                            s_i32_0 = l10;
                        } else {
                            l11 = 0i32;
                            l12 = 0i64;
                            l13 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i64_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            l15 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l11)?;
                            ops::i32_store(vm, 0, l16, 4u32, l15)?;
                            s_i32_0 = l16;
                        }
                    }
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_3;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                            l18 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l18, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    break 'blk_3;
                                }
                            }
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            'blk_8: {
                if ops::i64_ge_u(l5, l3) != 0 {
                    break 'blk_1;
                } else {
                }
            }
            l19 = l5;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l5, l3)) != 0 {
                        break 'blk_9;
                    }
                    l20 = l2;
                    l21 = l5;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    'blk_11: {
                        if ops::i64_lt_u(l21, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l22 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                            ops::i32_store(vm, 0, l24, 4u32, l23)?;
                            s_i32_0 = l24;
                        } else {
                            l25 = 0i32;
                            l26 = 0i64;
                            l27 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l28 = s_i32_0;
                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                            l29 = l28;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store8(vm, 0, l30, 0u32, l25)?;
                            ops::i32_store(vm, 0, l30, 4u32, l29)?;
                            s_i32_0 = l30;
                        }
                    }
                    l31 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                    'blk_12: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_9;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l32, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    break 'blk_9;
                                } else {
                                    l5 = ops::i64_add(l5, 1i64);
                                }
                            }
                        }
                    }
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            l33 = l2;
            l34 = l19;
            l35 = l5;
            'blk_14: {
                if ops::i64_le_u(l34, l35) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l35, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l36 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l33, l34, l35, host)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                    s_i32_0 = l38;
                } else {
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                    s_i32_0 = l42;
                }
            }
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                    l44 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l44, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l45 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_c95f94da616b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    l6 = l3;
    l7 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_le_u(l7, l8) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = ops::i64_le_u(l8, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, l8, host)?;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_8136eb092599(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    l6 = l3;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l4, 4u32)?;
    l7 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1));
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l8 = ops::i64_extend_i32_u(s_i32_0);
    'blk_2: {
        if ops::i64_le_u(l7, l8) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = ops::i64_le_u(l8, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, l8, host)?;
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
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l17, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_6b76c1d777d8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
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
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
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
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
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
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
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
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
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
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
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
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l4, host)?;
    'blk_1: {
        if ops::i64_eq(s_i64_0, 0i64) != 0 {
            l5 = l3;
            l6 = 58i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 10i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l9)?;
            ops::i32_store(vm, 0, l14, 20u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
            ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l16, 16u32, l5)?;
            ops::i32_store(vm, 0, l16, 20u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l17;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l18 = s_i32_0;
    l19 = 64i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    l23 = 100i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    l27 = 99i64;
    l28 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l29 = s_i32_1;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 16u32, l22)?;
    ops::i32_store(vm, 0, l31, 20u32, l26)?;
    ops::i32_store(vm, 0, l31, 24u32, l30)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l18, l31, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l32 = l3;
            l33 = 58i64;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            l37 = 32i64;
            l38 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l41, 16u32, l36)?;
            ops::i32_store(vm, 0, l41, 20u32, l40)?;
            l42 = l41;
            l43 = l4;
            l44 = 10i64;
            l45 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i64_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l48 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l48, 16u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l50, 16u32, l32)?;
            ops::i32_store(vm, 0, l50, 20u32, l42)?;
            ops::i32_store(vm, 0, l50, 24u32, l43)?;
            ops::i32_store(vm, 0, l50, 28u32, l49)?;
            l51 = l50;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t1 = l51;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t1);
        } else {
        }
    }
    l52 = ops::i64_add(l0, 2i64);
    s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l4, host)?;
    s_i64_0 = ops::i64_add(l52, s_i64_1);
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    'blk_3: {
        if ops::i64_le_u(s_i64_0, s_i64_1) != 0 {
            l53 = l3;
            l54 = 58i64;
            l55 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i64_store(vm, 0, l56, 0u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            l58 = 32i64;
            l59 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
            ops::i32_store(vm, 0, l62, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l62, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l62, 16u32, l57)?;
            ops::i32_store(vm, 0, l62, 20u32, l61)?;
            l63 = l62;
            l64 = l4;
            l65 = 10i64;
            l66 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l67 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l67, 0u32, l65)?;
            ops::i64_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
            ops::i32_store(vm, 0, l69, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l69, 16u32, l68)?;
            l70 = l69;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
            ops::i32_store(vm, 0, l71, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l71, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l71, 16u32, l53)?;
            ops::i32_store(vm, 0, l71, 20u32, l63)?;
            ops::i32_store(vm, 0, l71, 24u32, l64)?;
            ops::i32_store(vm, 0, l71, 28u32, l70)?;
            l72 = l71;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t2 = l72;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t2);
        } else {
        }
    }
    s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
    'blk_4: {
        if ops::i64_gt_u(s_i64_0, l52) != 0 {
            s_i64_0 = vm.get_mapped_i64(g_map, 1usize)?;
            s_i64_0 = ops::i64_sub(s_i64_0, l52);
        } else {
            s_i64_0 = 1i64;
        }
    }
    l73 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l18, host)?;
    l74 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
    'blk_5: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l75 = 1i32;
            l76 = 1i32;
            l77 = l74;
            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
            l78 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
            l79 = s_i32_0;
            l80 = 0i32;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l80, l79) != 0 {
                        break 'blk_6;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l78, ops::i32_mul(l80, 4i32)), 0u32)?;
                    l81 = s_i32_0;
                    'blk_8: {
                        l82 = 45i64;
                        l83 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l84 = s_i32_1;
                        ops::i64_store(vm, 0, l84, 0u32, l82)?;
                        ops::i64_store(vm, 0, l84, 8u32, l83)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l81, l84, host)?;
                        'blk_9: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l75 = 0i32;
                            } else {
                            }
                        }
                        l85 = 61i64;
                        l86 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                        l87 = s_i32_1;
                        ops::i64_store(vm, 0, l87, 0u32, l85)?;
                        ops::i64_store(vm, 0, l87, 8u32, l86)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l81, l87, host)?;
                        'blk_10: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l76 = 0i32;
                            } else {
                            }
                        }
                    }
                    l80 = ops::i32_add(l80, 1i32);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            'blk_11: {
                if l75 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l76;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    'blk_13: {
                        if l75 != 0 {
                            l88 = 45i64;
                            l89 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i64_store(vm, 0, l90, 0u32, l88)?;
                            ops::i64_store(vm, 0, l90, 8u32, l89)?;
                            l91 = l90;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 1i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l92, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l92, 16u32, l91)?;
                            s_i32_0 = l92;
                        } else {
                            l93 = 61i64;
                            l94 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l95 = s_i32_0;
                            ops::i64_store(vm, 0, l95, 0u32, l93)?;
                            ops::i64_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                            l97 = s_i32_0;
                            ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                            ops::i32_store(vm, 0, l97, 4u32, 1i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l97, 16u32, l96)?;
                            s_i32_0 = l97;
                        }
                    }
                    l98 = s_i32_0;
                    l99 = l3;
                    l100 = 58i64;
                    l101 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                    l103 = l102;
                    l104 = 32i64;
                    l105 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l106 = s_i32_0;
                    ops::i64_store(vm, 0, l106, 0u32, l104)?;
                    ops::i64_store(vm, 0, l106, 8u32, l105)?;
                    l107 = l106;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                    l108 = s_i32_0;
                    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
                    ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l108, 16u32, l103)?;
                    ops::i32_store(vm, 0, l108, 20u32, l107)?;
                    l109 = l108;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l98, l73, host)?;
                    l110 = s_i32_0;
                    l111 = 10i64;
                    l112 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i64_store(vm, 0, l113, 0u32, l111)?;
                    ops::i64_store(vm, 0, l113, 8u32, l112)?;
                    l114 = l113;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                    ops::i32_store(vm, 0, l115, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l115, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l115, 16u32, l114)?;
                    l116 = l115;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                    l117 = s_i32_0;
                    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                    ops::i32_store(vm, 0, l117, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l117, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l117, 16u32, l99)?;
                    ops::i32_store(vm, 0, l117, 20u32, l109)?;
                    ops::i32_store(vm, 0, l117, 24u32, l110)?;
                    ops::i32_store(vm, 0, l117, 28u32, l116)?;
                    l118 = l117;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    let __t3 = l118;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t3);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l119 = s_i32_0;
    l120 = 0i64;
    'blk_14: {
        'blk_15: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l119, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l120, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_14;
            }
            l121 = l119;
            l122 = l120;
            s_i32_1 = ops::i32_load(vm, 0, l121, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l122, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l123 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l121, l122, host)?;
                    l124 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l125 = s_i32_0;
                    ops::i32_store8(vm, 0, l125, 0u32, l123)?;
                    ops::i32_store(vm, 0, l125, 4u32, l124)?;
                    s_i32_0 = l125;
                } else {
                    l126 = 0i32;
                    l127 = 0i64;
                    l128 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i64_store(vm, 0, l129, 0u32, l127)?;
                    ops::i64_store(vm, 0, l129, 8u32, l128)?;
                    l130 = l129;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l131 = s_i32_0;
                    ops::i32_store8(vm, 0, l131, 0u32, l126)?;
                    ops::i32_store(vm, 0, l131, 4u32, l130)?;
                    s_i32_0 = l131;
                }
            }
            l132 = 1i32;
            l133 = 32i64;
            l134 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l135 = s_i32_1;
            ops::i64_store(vm, 0, l135, 0u32, l133)?;
            ops::i64_store(vm, 0, l135, 8u32, l134)?;
            l136 = l135;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l137 = s_i32_1;
            ops::i32_store8(vm, 0, l137, 0u32, l132)?;
            ops::i32_store(vm, 0, l137, 4u32, l136)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l137, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    l120 = ops::i64_add(l120, 1i64);
                } else {
                    break 'blk_14;
                }
            }
            continue 'blk_15;
            break 'blk_15;
        }
    }
    'blk_18: {
        if ops::i64_gt_u(l120, 4i64) != 0 {
            s_i64_0 = 4i64;
        } else {
            s_i64_0 = l120;
        }
    }
    l138 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l138, host)?;
    l139 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 14usize, 4i64, host)?;
    l140 = s_i32_0;
    l141 = l139;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l4, host)?;
    l142 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l142, 0u32)?;
    l143 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l142, 4u32)?;
    l144 = s_i32_0;
    vm.deduct_1(host)?;
    l145 = 0i32;
    'blk_19: {
        'blk_20: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l145, l144) != 0 {
                break 'blk_19;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l143, ops::i32_mul(l145, 4i32)), 0u32)?;
            l146 = s_i32_0;
            'blk_21: {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l146, host)?;
                l147 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l141, host)?;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
                'blk_22: {
                    if ops::i64_eq(s_i64_0, 0i64) != 0 {
                        l148 = l141;
                        l149 = l146;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                        l150 = s_i32_0;
                        ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                        ops::i32_store(vm, 0, l150, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l150, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l150, 16u32, l148)?;
                        ops::i32_store(vm, 0, l150, 20u32, l149)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l150, host)?;
                        l141 = s_i32_0;
                    } else {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, l141, host)?;
                        'blk_23: {
                            if ops::i64_le_u(ops::i64_add(ops::i64_add(s_i64_0, 1i64), l147), l73) != 0 {
                                l151 = l141;
                                l152 = 32i64;
                                l153 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l154 = s_i32_0;
                                ops::i64_store(vm, 0, l154, 0u32, l152)?;
                                ops::i64_store(vm, 0, l154, 8u32, l153)?;
                                l155 = l154;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l156 = s_i32_0;
                                ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                                ops::i32_store(vm, 0, l156, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l156, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l156, 16u32, l155)?;
                                l157 = l156;
                                l158 = l146;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 28i32, host)?;
                                l159 = s_i32_0;
                                ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                                ops::i32_store(vm, 0, l159, 4u32, 3i32)?;
                                ops::i32_store(vm, 0, l159, 8u32, 3i32)?;
                                ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l159, 16u32, l151)?;
                                ops::i32_store(vm, 0, l159, 20u32, l157)?;
                                ops::i32_store(vm, 0, l159, 24u32, l158)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l159, host)?;
                                l141 = s_i32_0;
                            } else {
                                l160 = l3;
                                l161 = 58i64;
                                l162 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l163 = s_i32_1;
                                ops::i64_store(vm, 0, l163, 0u32, l161)?;
                                ops::i64_store(vm, 0, l163, 8u32, l162)?;
                                l164 = l163;
                                l165 = 32i64;
                                l166 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l167 = s_i32_1;
                                ops::i64_store(vm, 0, l167, 0u32, l165)?;
                                ops::i64_store(vm, 0, l167, 8u32, l166)?;
                                l168 = l167;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                                l169 = s_i32_1;
                                ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                                ops::i32_store(vm, 0, l169, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l169, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l169, 16u32, l164)?;
                                ops::i32_store(vm, 0, l169, 20u32, l168)?;
                                l170 = l169;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l141, host)?;
                                l171 = s_i32_1;
                                l172 = 10i64;
                                l173 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                l174 = s_i32_1;
                                ops::i64_store(vm, 0, l174, 0u32, l172)?;
                                ops::i64_store(vm, 0, l174, 8u32, l173)?;
                                l175 = l174;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                                l176 = s_i32_1;
                                ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                                ops::i32_store(vm, 0, l176, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l176, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l176, 16u32, l175)?;
                                l177 = l176;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
                                l178 = s_i32_1;
                                ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                ops::i32_store(vm, 0, l178, 4u32, 4i32)?;
                                ops::i32_store(vm, 0, l178, 8u32, 4i32)?;
                                ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l178, 16u32, l160)?;
                                ops::i32_store(vm, 0, l178, 20u32, l170)?;
                                ops::i32_store(vm, 0, l178, 24u32, l171)?;
                                ops::i32_store(vm, 0, l178, 28u32, l177)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l178, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l140, s_i32_1, host)?;
                                l179 = l139;
                                l180 = l146;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
                                l181 = s_i32_0;
                                ops::i32_store(vm, 0, l181, 0u32, ops::i32_add(l181, 16i32))?;
                                ops::i32_store(vm, 0, l181, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l181, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l181, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l181, 16u32, l179)?;
                                ops::i32_store(vm, 0, l181, 20u32, l180)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l181, host)?;
                                l141 = s_i32_0;
                            }
                        }
                    }
                }
            }
            l145 = ops::i32_add(l145, 1i32);
            continue 'blk_20;
            break 'blk_20;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l141, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_24: {
        if ops::i64_gt_u(s_i64_0, 0i64) != 0 {
            l182 = l3;
            l183 = 58i64;
            l184 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l185 = s_i32_1;
            ops::i64_store(vm, 0, l185, 0u32, l183)?;
            ops::i64_store(vm, 0, l185, 8u32, l184)?;
            l186 = l185;
            l187 = 32i64;
            l188 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l189 = s_i32_1;
            ops::i64_store(vm, 0, l189, 0u32, l187)?;
            ops::i64_store(vm, 0, l189, 8u32, l188)?;
            l190 = l189;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
            l191 = s_i32_1;
            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
            ops::i32_store(vm, 0, l191, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l191, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l191, 16u32, l186)?;
            ops::i32_store(vm, 0, l191, 20u32, l190)?;
            l192 = l191;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l141, host)?;
            l193 = s_i32_1;
            l194 = 10i64;
            l195 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l196 = s_i32_1;
            ops::i64_store(vm, 0, l196, 0u32, l194)?;
            ops::i64_store(vm, 0, l196, 8u32, l195)?;
            l197 = l196;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l198 = s_i32_1;
            ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
            ops::i32_store(vm, 0, l198, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l198, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l198, 16u32, l197)?;
            l199 = l198;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 32i32, host)?;
            l200 = s_i32_1;
            ops::i32_store(vm, 0, l200, 0u32, ops::i32_add(l200, 16i32))?;
            ops::i32_store(vm, 0, l200, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l200, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l200, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l200, 16u32, l182)?;
            ops::i32_store(vm, 0, l200, 20u32, l192)?;
            ops::i32_store(vm, 0, l200, 24u32, l193)?;
            ops::i32_store(vm, 0, l200, 28u32, l199)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l200, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l140, s_i32_1, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l201 = s_i32_0;
    ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
    ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
    l202 = l201;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l140, host)?;
    l203 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    let __t4 = l202;
    let __t5 = l203;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 18usize, __t4, __t5);
    }

    #[inline(never)]
    pub fn f_6b76c1d777d8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6b76c1d777d8_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_72f54bbff774_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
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
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l7 = s_i32_0;
    l8 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_3: {
                s_i32_1 = dispatch.call_p_i64_i32_ret_i32(vm, c_map, 2usize, l0, l12, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_4: {
        if ops::i32_eqz(l3) != 0 {
            l13 = l4;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l14 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l0, host)?;
                    l15 = s_i32_1;
                    l16 = 58i64;
                    l17 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l18 = s_i32_1;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    l20 = 32i64;
                    l21 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l22 = s_i32_1;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = 64i64;
                    l25 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l26 = s_i32_1;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    l27 = l26;
                    l28 = 100i64;
                    l29 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l30 = s_i32_1;
                    ops::i64_store(vm, 0, l30, 0u32, l28)?;
                    ops::i64_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    l32 = 99i64;
                    l33 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l34 = s_i32_1;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = 32i64;
                    l37 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l38 = s_i32_1;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 40i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l40, 16u32, l19)?;
                    ops::i32_store(vm, 0, l40, 20u32, l23)?;
                    ops::i32_store(vm, 0, l40, 24u32, l27)?;
                    ops::i32_store(vm, 0, l40, 28u32, l31)?;
                    ops::i32_store(vm, 0, l40, 32u32, l35)?;
                    ops::i32_store(vm, 0, l40, 36u32, l39)?;
                    l41 = l40;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
                    l42 = s_i32_1;
                    l43 = 10i64;
                    l44 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l45 = s_i32_1;
                    ops::i64_store(vm, 0, l45, 0u32, l43)?;
                    ops::i64_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l47 = s_i32_1;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l47, 16u32, l46)?;
                    l48 = l47;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
                    l49 = s_i32_1;
                    ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                    ops::i32_store(vm, 0, l49, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l49, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l49, 16u32, l15)?;
                    ops::i32_store(vm, 0, l49, 20u32, l41)?;
                    ops::i32_store(vm, 0, l49, 24u32, l42)?;
                    ops::i32_store(vm, 0, l49, 28u32, l48)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l49, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
    l50 = l5;
    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l50, 4u32)?;
            l51 = s_i32_0;
            l52 = l51;
            l53 = 32i64;
            l54 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l55 = s_i32_1;
            ops::i64_store(vm, 0, l55, 0u32, l53)?;
            ops::i64_store(vm, 0, l55, 8u32, l54)?;
            l56 = l55;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l57 = s_i32_1;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l57, 16u32, l56)?;
            l58 = l57;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l59 = s_i32_1;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l59, 16u32, l52)?;
            ops::i32_store(vm, 0, l59, 20u32, l58)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l59, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
        } else {
            'blk_7: {
                if l2 != 0 {
                    l60 = 112i64;
                    l61 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l62 = s_i32_1;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    l64 = 117i64;
                    l65 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l66 = s_i32_1;
                    ops::i64_store(vm, 0, l66, 0u32, l64)?;
                    ops::i64_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    l68 = 98i64;
                    l69 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l70 = s_i32_1;
                    ops::i64_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    l72 = 32i64;
                    l73 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l74 = s_i32_1;
                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    l75 = l74;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l76, 16u32, l63)?;
                    ops::i32_store(vm, 0, l76, 20u32, l67)?;
                    ops::i32_store(vm, 0, l76, 24u32, l71)?;
                    ops::i32_store(vm, 0, l76, 28u32, l75)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, l76, host)?;
                    'blk_8: {
                        if l3 != 0 {
                            l77 = l4;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                                    l78 = s_i32_0;
                                    l79 = 100i64;
                                    l80 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l81 = s_i32_1;
                                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                                    l82 = l81;
                                    l83 = 99i64;
                                    l84 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l85 = s_i32_1;
                                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                                    l86 = l85;
                                    l87 = 47i64;
                                    l88 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l89 = s_i32_1;
                                    ops::i64_store(vm, 0, l89, 0u32, l87)?;
                                    ops::i64_store(vm, 0, l89, 8u32, l88)?;
                                    l90 = l89;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l91 = s_i32_1;
                                    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
                                    ops::i32_store(vm, 0, l91, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l91, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l91, 16u32, l82)?;
                                    ops::i32_store(vm, 0, l91, 20u32, l86)?;
                                    ops::i32_store(vm, 0, l91, 24u32, l90)?;
                                    l92 = l91;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l78, host)?;
                                    l93 = s_i32_1;
                                    l94 = 32i64;
                                    l95 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l96 = s_i32_1;
                                    ops::i64_store(vm, 0, l96, 0u32, l94)?;
                                    ops::i64_store(vm, 0, l96, 8u32, l95)?;
                                    l97 = l96;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                                    l98 = s_i32_1;
                                    ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                                    ops::i32_store(vm, 0, l98, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l98, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l98, 16u32, l97)?;
                                    l99 = l98;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                    l100 = s_i32_1;
                                    ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                                    ops::i32_store(vm, 0, l100, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l100, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l100, 16u32, l92)?;
                                    ops::i32_store(vm, 0, l100, 20u32, l93)?;
                                    ops::i32_store(vm, 0, l100, 24u32, l99)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l100, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l7, s_i32_1, host)?;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l101, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    l102 = l101;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l7, host)?;
    l103 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    let __t0 = l102;
    let __t1 = l103;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 9usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_72f54bbff774(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_72f54bbff774_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9b9b118bd5de_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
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
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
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
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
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
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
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
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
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
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l3 = s_i32_0;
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
                s_i32_1 = dispatch.call_p_i64_i32_ret_i32(vm, c_map, 2usize, 0i64, l7, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
    l11 = s_i32_0;
    l12 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l12, l11) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
            l13 = s_i32_0;
            'blk_6: {
                s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                l14 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                l15 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                        l16 = s_i32_0;
                        l17 = l14;
                        l18 = 32i64;
                        l19 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l20 = s_i32_0;
                        ops::i64_store(vm, 0, l20, 0u32, l18)?;
                        ops::i64_store(vm, 0, l20, 8u32, l19)?;
                        l21 = l20;
                        l22 = 97i64;
                        l23 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l24 = s_i32_0;
                        ops::i64_store(vm, 0, l24, 0u32, l22)?;
                        ops::i64_store(vm, 0, l24, 8u32, l23)?;
                        l25 = l24;
                        l26 = 115i64;
                        l27 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l28 = s_i32_0;
                        ops::i64_store(vm, 0, l28, 0u32, l26)?;
                        ops::i64_store(vm, 0, l28, 8u32, l27)?;
                        l29 = l28;
                        l30 = 32i64;
                        l31 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l32 = s_i32_0;
                        ops::i64_store(vm, 0, l32, 0u32, l30)?;
                        ops::i64_store(vm, 0, l32, 8u32, l31)?;
                        l33 = l32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
                        l34 = s_i32_0;
                        ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                        ops::i32_store(vm, 0, l34, 4u32, 4i32)?;
                        ops::i32_store(vm, 0, l34, 8u32, 4i32)?;
                        ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l34, 16u32, l21)?;
                        ops::i32_store(vm, 0, l34, 20u32, l25)?;
                        ops::i32_store(vm, 0, l34, 24u32, l29)?;
                        ops::i32_store(vm, 0, l34, 28u32, l33)?;
                        l35 = l34;
                        l36 = l16;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                        l37 = s_i32_0;
                        ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                        ops::i32_store(vm, 0, l37, 4u32, 3i32)?;
                        ops::i32_store(vm, 0, l37, 8u32, 3i32)?;
                        ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l37, 16u32, l17)?;
                        ops::i32_store(vm, 0, l37, 20u32, l35)?;
                        ops::i32_store(vm, 0, l37, 24u32, l36)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l37, host)?;
                    } else {
                        s_i32_0 = l14;
                    }
                }
                l38 = s_i32_0;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l8, l38, host)?;
            }
            l12 = ops::i32_add(l12, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l8, host)?;
    l39 = s_i32_0;
    l40 = 117i64;
    l41 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    l44 = 115i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    l47 = l46;
    l48 = 101i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    l52 = 32i64;
    l53 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l54 = s_i32_0;
    ops::i64_store(vm, 0, l54, 0u32, l52)?;
    ops::i64_store(vm, 0, l54, 8u32, l53)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l56, 16u32, l43)?;
    ops::i32_store(vm, 0, l56, 20u32, l47)?;
    ops::i32_store(vm, 0, l56, 24u32, l51)?;
    ops::i32_store(vm, 0, l56, 28u32, l55)?;
    l57 = l56;
    l58 = 47i64;
    l59 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i64_store(vm, 0, l60, 0u32, l58)?;
    ops::i64_store(vm, 0, l60, 8u32, l59)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
    ops::i32_store(vm, 0, l62, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l62, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l62, 16u32, l61)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l62, s_i32_1, host)?;
    l63 = s_i32_0;
    l64 = 58i64;
    l65 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l66 = s_i32_0;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    l67 = l66;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l68, 16u32, l67)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
    ops::i32_store(vm, 0, l70, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l70, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l70, 16u32, l57)?;
    ops::i32_store(vm, 0, l70, 20u32, l63)?;
    ops::i32_store(vm, 0, l70, 24u32, l69)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l70, host)?;
    l71 = s_i32_0;
    l72 = l71;
    l73 = 32i64;
    l74 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l75 = s_i32_0;
    ops::i64_store(vm, 0, l75, 0u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l77 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l77, 16u32, l76)?;
    l78 = l77;
    l79 = 32i64;
    l80 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i64_store(vm, 0, l81, 0u32, l79)?;
    ops::i64_store(vm, 0, l81, 8u32, l80)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l83, 16u32, l82)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l83, l39, host)?;
    l84 = s_i32_0;
    l85 = 32i64;
    l86 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i64_store(vm, 0, l87, 0u32, l85)?;
    ops::i64_store(vm, 0, l87, 8u32, l86)?;
    l88 = l87;
    l89 = 125i64;
    l90 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    l92 = l91;
    l93 = 46i64;
    l94 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    l96 = l95;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l97 = s_i32_0;
    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
    ops::i32_store(vm, 0, l97, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l97, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l97, 16u32, l88)?;
    ops::i32_store(vm, 0, l97, 20u32, l92)?;
    ops::i32_store(vm, 0, l97, 24u32, l96)?;
    l98 = l97;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
    l99 = s_i32_0;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 16u32, l72)?;
    ops::i32_store(vm, 0, l99, 20u32, l78)?;
    ops::i32_store(vm, 0, l99, 24u32, l84)?;
    ops::i32_store(vm, 0, l99, 28u32, l98)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l99, host)?;
    l100 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l100, host)?;
    s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
    'blk_8: {
        if ops::i64_le_u(s_i64_0, s_i64_1) != 0 {
            l101 = l100;
            l102 = 10i64;
            l103 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l104 = s_i32_1;
            ops::i64_store(vm, 0, l104, 0u32, l102)?;
            ops::i64_store(vm, 0, l104, 8u32, l103)?;
            l105 = l104;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l106 = s_i32_1;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l106, 16u32, l105)?;
            l107 = l106;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l108 = s_i32_1;
            ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
            ops::i32_store(vm, 0, l108, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l108, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l108, 16u32, l101)?;
            ops::i32_store(vm, 0, l108, 20u32, l107)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l108, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
            ops::i32_store(vm, 0, l109, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
            l110 = l109;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
            l111 = s_i32_0;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l110;
            let __t1 = l111;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 8usize, __t0, __t1);
        } else {
        }
    }
    l112 = l71;
    l113 = 10i64;
    l114 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l115 = s_i32_1;
    ops::i64_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    l116 = l115;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
    l117 = s_i32_1;
    ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
    ops::i32_store(vm, 0, l117, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l117, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l117, 16u32, l116)?;
    l118 = l117;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
    l119 = s_i32_1;
    ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
    ops::i32_store(vm, 0, l119, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l119, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l119, 16u32, l112)?;
    ops::i32_store(vm, 0, l119, 20u32, l118)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l119, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l121 = s_i32_0;
    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
    ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
    l120 = l121;
    l122 = l39;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
    l123 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
    l124 = s_i32_0;
    l125 = 0i32;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l125, l124) != 0 {
                break 'blk_9;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l123, ops::i32_mul(l125, 4i32)), 0u32)?;
            l126 = s_i32_0;
            'blk_11: {
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l120, host)?;
                'blk_12: {
                    if ops::i64_eq(s_i64_0, 0i64) != 0 {
                        l127 = 32i64;
                        l128 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l129 = s_i32_0;
                        ops::i64_store(vm, 0, l129, 0u32, l127)?;
                        ops::i64_store(vm, 0, l129, 8u32, l128)?;
                        l130 = l129;
                        l131 = 32i64;
                        l132 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l133 = s_i32_0;
                        ops::i64_store(vm, 0, l133, 0u32, l131)?;
                        ops::i64_store(vm, 0, l133, 8u32, l132)?;
                        l134 = l133;
                        l135 = 32i64;
                        l136 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l137 = s_i32_0;
                        ops::i64_store(vm, 0, l137, 0u32, l135)?;
                        ops::i64_store(vm, 0, l137, 8u32, l136)?;
                        l138 = l137;
                        l139 = 32i64;
                        l140 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                        l141 = s_i32_0;
                        ops::i64_store(vm, 0, l141, 0u32, l139)?;
                        ops::i64_store(vm, 0, l141, 8u32, l140)?;
                        l142 = l141;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
                        l143 = s_i32_0;
                        ops::i32_store(vm, 0, l143, 0u32, ops::i32_add(l143, 16i32))?;
                        ops::i32_store(vm, 0, l143, 4u32, 4i32)?;
                        ops::i32_store(vm, 0, l143, 8u32, 4i32)?;
                        ops::i32_store(vm, 0, l143, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l143, 16u32, l130)?;
                        ops::i32_store(vm, 0, l143, 20u32, l134)?;
                        ops::i32_store(vm, 0, l143, 24u32, l138)?;
                        ops::i32_store(vm, 0, l143, 28u32, l142)?;
                        l144 = l143;
                        l145 = l126;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                        l146 = s_i32_0;
                        ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                        ops::i32_store(vm, 0, l146, 4u32, 2i32)?;
                        ops::i32_store(vm, 0, l146, 8u32, 2i32)?;
                        ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                        ops::i32_store(vm, 0, l146, 16u32, l144)?;
                        ops::i32_store(vm, 0, l146, 20u32, l145)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l146, host)?;
                        l120 = s_i32_0;
                    } else {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l120, host)?;
                        s_i64_1 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l126, host)?;
                        s_i64_0 = ops::i64_add(ops::i64_add(s_i64_0, 1i64), s_i64_1);
                        s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
                        'blk_13: {
                            if ops::i64_le_u(s_i64_0, s_i64_1) != 0 {
                                l147 = l120;
                                l148 = 32i64;
                                l149 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l150 = s_i32_0;
                                ops::i64_store(vm, 0, l150, 0u32, l148)?;
                                ops::i64_store(vm, 0, l150, 8u32, l149)?;
                                l151 = l150;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                                l152 = s_i32_0;
                                ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                ops::i32_store(vm, 0, l152, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l152, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l152, 16u32, l151)?;
                                l153 = l152;
                                l154 = l126;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                                l155 = s_i32_0;
                                ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
                                ops::i32_store(vm, 0, l155, 4u32, 3i32)?;
                                ops::i32_store(vm, 0, l155, 8u32, 3i32)?;
                                ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l155, 16u32, l147)?;
                                ops::i32_store(vm, 0, l155, 20u32, l153)?;
                                ops::i32_store(vm, 0, l155, 24u32, l154)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l155, host)?;
                                l120 = s_i32_0;
                            } else {
                                l156 = l120;
                                l157 = 10i64;
                                l158 = 0i64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l159 = s_i32_1;
                                ops::i64_store(vm, 0, l159, 0u32, l157)?;
                                ops::i64_store(vm, 0, l159, 8u32, l158)?;
                                l160 = l159;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                                l161 = s_i32_1;
                                ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                                ops::i32_store(vm, 0, l161, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l161, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l161, 16u32, l160)?;
                                l162 = l161;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                                l163 = s_i32_1;
                                ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                                ops::i32_store(vm, 0, l163, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l163, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l163, 16u32, l156)?;
                                ops::i32_store(vm, 0, l163, 20u32, l162)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l163, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
                                l164 = 32i64;
                                l165 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l166 = s_i32_0;
                                ops::i64_store(vm, 0, l166, 0u32, l164)?;
                                ops::i64_store(vm, 0, l166, 8u32, l165)?;
                                l167 = l166;
                                l168 = 32i64;
                                l169 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l170 = s_i32_0;
                                ops::i64_store(vm, 0, l170, 0u32, l168)?;
                                ops::i64_store(vm, 0, l170, 8u32, l169)?;
                                l171 = l170;
                                l172 = 32i64;
                                l173 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l174 = s_i32_0;
                                ops::i64_store(vm, 0, l174, 0u32, l172)?;
                                ops::i64_store(vm, 0, l174, 8u32, l173)?;
                                l175 = l174;
                                l176 = 32i64;
                                l177 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                l178 = s_i32_0;
                                ops::i64_store(vm, 0, l178, 0u32, l176)?;
                                ops::i64_store(vm, 0, l178, 8u32, l177)?;
                                l179 = l178;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 32i32, host)?;
                                l180 = s_i32_0;
                                ops::i32_store(vm, 0, l180, 0u32, ops::i32_add(l180, 16i32))?;
                                ops::i32_store(vm, 0, l180, 4u32, 4i32)?;
                                ops::i32_store(vm, 0, l180, 8u32, 4i32)?;
                                ops::i32_store(vm, 0, l180, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l180, 16u32, l167)?;
                                ops::i32_store(vm, 0, l180, 20u32, l171)?;
                                ops::i32_store(vm, 0, l180, 24u32, l175)?;
                                ops::i32_store(vm, 0, l180, 28u32, l179)?;
                                l181 = l180;
                                l182 = l126;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                                l183 = s_i32_0;
                                ops::i32_store(vm, 0, l183, 0u32, ops::i32_add(l183, 16i32))?;
                                ops::i32_store(vm, 0, l183, 4u32, 2i32)?;
                                ops::i32_store(vm, 0, l183, 8u32, 2i32)?;
                                ops::i32_store(vm, 0, l183, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l183, 16u32, l181)?;
                                ops::i32_store(vm, 0, l183, 20u32, l182)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l183, host)?;
                                l120 = s_i32_0;
                            }
                        }
                    }
                }
            }
            l125 = ops::i32_add(l125, 1i32);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l120, host)?;
    'blk_14: {
        if ops::i64_gt_u(s_i64_0, 0i64) != 0 {
            l184 = l120;
            l185 = 10i64;
            l186 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l187 = s_i32_1;
            ops::i64_store(vm, 0, l187, 0u32, l185)?;
            ops::i64_store(vm, 0, l187, 8u32, l186)?;
            l188 = l187;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l189 = s_i32_1;
            ops::i32_store(vm, 0, l189, 0u32, ops::i32_add(l189, 16i32))?;
            ops::i32_store(vm, 0, l189, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l189, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l189, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l189, 16u32, l188)?;
            l190 = l189;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l191 = s_i32_1;
            ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
            ops::i32_store(vm, 0, l191, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l191, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l191, 16u32, l184)?;
            ops::i32_store(vm, 0, l191, 20u32, l190)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l191, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
        } else {
        }
    }
    l192 = 125i64;
    l193 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l194 = s_i32_1;
    ops::i64_store(vm, 0, l194, 0u32, l192)?;
    ops::i64_store(vm, 0, l194, 8u32, l193)?;
    l195 = l194;
    l196 = 46i64;
    l197 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l198 = s_i32_1;
    ops::i64_store(vm, 0, l198, 0u32, l196)?;
    ops::i64_store(vm, 0, l198, 8u32, l197)?;
    l199 = l198;
    l200 = 10i64;
    l201 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l202 = s_i32_1;
    ops::i64_store(vm, 0, l202, 0u32, l200)?;
    ops::i64_store(vm, 0, l202, 8u32, l201)?;
    l203 = l202;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
    l204 = s_i32_1;
    ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
    ops::i32_store(vm, 0, l204, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l204, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l204, 16u32, l195)?;
    ops::i32_store(vm, 0, l204, 20u32, l199)?;
    ops::i32_store(vm, 0, l204, 24u32, l203)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l204, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l205 = s_i32_0;
    ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
    ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
    l206 = l205;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l207 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t2 = l206;
    let __t3 = l207;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 8usize, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_9b9b118bd5de(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9b9b118bd5de_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ce4585a64f30_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 118i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    l6 = 47i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l5)?;
    ops::i32_store(vm, 0, l10, 20u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l11 = 112i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            l15 = 117i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            l19 = 98i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = 32i64;
            l24 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_1;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = 118i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            l31 = 47i64;
            l32 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
            l35 = s_i32_1;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 6i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 6i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l35, 16u32, l14)?;
            ops::i32_store(vm, 0, l35, 20u32, l18)?;
            ops::i32_store(vm, 0, l35, 24u32, l22)?;
            ops::i32_store(vm, 0, l35, 28u32, l26)?;
            ops::i32_store(vm, 0, l35, 32u32, l30)?;
            ops::i32_store(vm, 0, l35, 36u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l36 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l36));
        } else {
        }
    }
    l37 = 112i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    l40 = l39;
    l41 = 117i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    l44 = l43;
    l45 = 98i64;
    l46 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l47 = s_i32_1;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    l48 = l47;
    l49 = 32i64;
    l50 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_1;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    l52 = l51;
    vm.deduct_1(host)?;
    l53 = 100i64;
    l54 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    l56 = l55;
    l57 = 99i64;
    l58 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    l60 = l59;
    l61 = 47i64;
    l62 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l63 = s_i32_1;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    l64 = l63;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l65 = s_i32_1;
    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
    ops::i32_store(vm, 0, l65, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l65, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l65, 16u32, l40)?;
    ops::i32_store(vm, 0, l65, 20u32, l44)?;
    ops::i32_store(vm, 0, l65, 24u32, l48)?;
    ops::i32_store(vm, 0, l65, 28u32, l52)?;
    ops::i32_store(vm, 0, l65, 32u32, l56)?;
    ops::i32_store(vm, 0, l65, 36u32, l60)?;
    ops::i32_store(vm, 0, l65, 40u32, l64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l65, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
            l67 = ops::i64_extend_i32_u(s_i32_0);
            l68 = 7i64;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l68, l67)) != 0 {
                        break 'blk_4;
                    }
                    l69 = l66;
                    l70 = l68;
                    s_i32_1 = ops::i32_load(vm, 0, l69, 4u32)?;
                    'blk_6: {
                        if ops::i64_lt_u(l70, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l71 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l69, l70, host)?;
                            l72 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l73 = s_i32_0;
                            ops::i32_store8(vm, 0, l73, 0u32, l71)?;
                            ops::i32_store(vm, 0, l73, 4u32, l72)?;
                            s_i32_0 = l73;
                        } else {
                            l74 = 0i32;
                            l75 = 0i64;
                            l76 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l77 = s_i32_0;
                            ops::i64_store(vm, 0, l77, 0u32, l75)?;
                            ops::i64_store(vm, 0, l77, 8u32, l76)?;
                            l78 = l77;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store8(vm, 0, l79, 0u32, l74)?;
                            ops::i32_store(vm, 0, l79, 4u32, l78)?;
                            s_i32_0 = l79;
                        }
                    }
                    l80 = 1i32;
                    l81 = 32i64;
                    l82 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l83 = s_i32_1;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l85 = s_i32_1;
                    ops::i32_store8(vm, 0, l85, 0u32, l80)?;
                    ops::i32_store(vm, 0, l85, 4u32, l84)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l85, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            l86 = l66;
                            l87 = ops::i64_add(l68, 1i64);
                            l88 = l67;
                            'blk_8: {
                                if ops::i64_le_u(l87, l88) != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                                    s_i32_0 = ops::i64_le_u(l88, ops::i64_extend_i32_u(s_i32_1));
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    l89 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l86, l87, l88, host)?;
                                    l90 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l91 = s_i32_0;
                                    ops::i32_store8(vm, 0, l91, 0u32, l89)?;
                                    ops::i32_store(vm, 0, l91, 4u32, l90)?;
                                    s_i32_0 = l91;
                                } else {
                                    l92 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l93 = s_i32_0;
                                    ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                                    ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                                    l94 = l93;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store8(vm, 0, l95, 0u32, l92)?;
                                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                    s_i32_0 = l95;
                                }
                            }
                            l96 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 0u32)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l96, 4u32)?;
                                    l97 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l97, host)?;
                                    l98 = s_i32_0;
                                    l99 = 118i64;
                                    l100 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i64_store(vm, 0, l101, 0u32, l99)?;
                                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                                    l102 = l101;
                                    l103 = 47i64;
                                    l104 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i64_store(vm, 0, l105, 0u32, l103)?;
                                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                    l106 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l107, 16u32, l102)?;
                                    ops::i32_store(vm, 0, l107, 20u32, l106)?;
                                    l108 = l107;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t0 = l98;
                                    let __t1 = l108;
                                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
                                } else {
                                    l109 = 0i32;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l109));
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l68 = ops::i64_add(l68, 1i64);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
        } else {
        }
    }
    l110 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l110));
    }

    #[inline(never)]
    pub fn f_ce4585a64f30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ce4585a64f30_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f3cdfe29059f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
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
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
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
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                    l12 = l11;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l13 = s_i32_0;
                    ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    s_i32_0 = l13;
                }
            }
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l17, host)?;
            s_i64_1 = vm.get_mapped_i64(g_map, 1usize)?;
            'blk_5: {
                if ops::i64_gt_u(s_i64_0, s_i64_1) != 0 {
                    l18 = 0i32;
                    l19 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l18)?;
                    ops::i32_store8(vm, 0, l20, 1u32, l19)?;
                    l21 = l20;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l21);
                } else {
                }
            }
            l22 = 32i64;
            l23 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_1;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l26 = s_i32_1;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l26, 16u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l17, l26, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l27 = 0i32;
                    l28 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l29, 1u32, l28)?;
                    l30 = l29;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l30);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l17, host)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            'blk_7: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l32 = 0i64;
                    'blk_8: {
                        'blk_9: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l31, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l32, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_8;
                            }
                            l33 = l31;
                            l34 = l32;
                            s_i32_1 = ops::i32_load(vm, 0, l33, 4u32)?;
                            'blk_10: {
                                if ops::i64_lt_u(l34, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l35 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l33, l34, host)?;
                                    l36 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l37 = s_i32_0;
                                    ops::i32_store8(vm, 0, l37, 0u32, l35)?;
                                    ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                    s_i32_0 = l37;
                                } else {
                                    l38 = 0i32;
                                    l39 = 0i64;
                                    l40 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                    l42 = l41;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l43 = s_i32_0;
                                    ops::i32_store8(vm, 0, l43, 0u32, l38)?;
                                    ops::i32_store(vm, 0, l43, 4u32, l42)?;
                                    s_i32_0 = l43;
                                }
                            }
                            l44 = 1i32;
                            l45 = 32i64;
                            l46 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            l48 = l47;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l49 = s_i32_1;
                            ops::i32_store8(vm, 0, l49, 0u32, l44)?;
                            ops::i32_store(vm, 0, l49, 4u32, l48)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l49, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l32 = ops::i64_add(l32, 1i64);
                                } else {
                                    break 'blk_8;
                                }
                            }
                            continue 'blk_9;
                            break 'blk_9;
                        }
                    }
                    l50 = l32;
                    l51 = 4i64;
                    'blk_12: {
                        if ops::i64_eq(l51, 0i64) != 0 {
                            l52 = 0i32;
                            l53 = 0i64;
                            l54 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store8(vm, 0, l55, 0u32, l52)?;
                            ops::i64_store(vm, 0, l55, 8u32, l53)?;
                            ops::i32_store8(vm, 0, l55, 16u32, l54)?;
                            s_i32_0 = l55;
                        } else {
                            l56 = 1i32;
                            s_i64_0 = ops::i64_rem_u(l50, l51)?;
                            l57 = s_i64_0;
                            l58 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l59 = s_i32_0;
                            ops::i32_store8(vm, 0, l59, 0u32, l56)?;
                            ops::i64_store(vm, 0, l59, 8u32, l57)?;
                            ops::i32_store8(vm, 0, l59, 16u32, l58)?;
                            s_i32_0 = l59;
                        }
                    }
                    l60 = s_i32_0;
                    l61 = 0i64;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 0u32)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l60, 8u32)?;
                        } else {
                            s_i64_0 = l61;
                        }
                    }
                    'blk_14: {
                        if ops::i64_ne(s_i64_0, 0i64) != 0 {
                            l62 = 0i32;
                            l63 = 4i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l64 = s_i32_0;
                            ops::i32_store8(vm, 0, l64, 0u32, l62)?;
                            ops::i32_store8(vm, 0, l64, 1u32, l63)?;
                            l65 = l64;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l65);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l66 = l4;
                    'blk_16: {
                        'blk_17: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_gt_u(l66, 0i64)) != 0 {
                                break 'blk_16;
                            }
                            l67 = ops::i64_sub(l66, 1i64);
                            l68 = l2;
                            l69 = l67;
                            s_i32_1 = ops::i32_load(vm, 0, l68, 4u32)?;
                            'blk_18: {
                                if ops::i64_lt_u(l69, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l70 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l68, l69, host)?;
                                    l71 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l72 = s_i32_0;
                                    ops::i32_store8(vm, 0, l72, 0u32, l70)?;
                                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                                    s_i32_0 = l72;
                                } else {
                                    l73 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l74 = s_i32_0;
                                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                                    l75 = l74;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l76 = s_i32_0;
                                    ops::i32_store8(vm, 0, l76, 0u32, l73)?;
                                    ops::i32_store(vm, 0, l76, 4u32, l75)?;
                                    s_i32_0 = l76;
                                }
                            }
                            l77 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = l78;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    s_i32_0 = l79;
                                }
                            }
                            l80 = s_i32_0;
                            l81 = 58i64;
                            l82 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l83 = s_i32_1;
                            ops::i64_store(vm, 0, l83, 0u32, l81)?;
                            ops::i64_store(vm, 0, l83, 8u32, l82)?;
                            l84 = l83;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                            l85 = s_i32_1;
                            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                            ops::i32_store(vm, 0, l85, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l85, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l85, 16u32, l84)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l80, l85, host)?;
                            'blk_20: {
                                if s_i32_0 != 0 {
                                    l66 = l67;
                                } else {
                                    break 'blk_16;
                                }
                            }
                            continue 'blk_17;
                            break 'blk_17;
                        }
                    }
                    'blk_21: {
                        if ops::i64_gt_u(l66, 0i64) != 0 {
                            l86 = l2;
                            l87 = ops::i64_sub(l66, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l86, 4u32)?;
                            'blk_22: {
                                if ops::i64_lt_u(l87, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l88 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l86, l87, host)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store8(vm, 0, l90, 0u32, l88)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l90, 4u32, l89)?;
                                    s_i32_0 = l90;
                                } else {
                                    l91 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                    l93 = l92;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store8(vm, 0, l94, 0u32, l91)?;
                                    ops::i32_store(vm, 0, l94, 4u32, l93)?;
                                    s_i32_0 = l94;
                                }
                            }
                            l95 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
                            'blk_23: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = l96;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    s_i32_0 = l97;
                                }
                            }
                            l98 = s_i32_0;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l98, host)?;
                            'blk_24: {
                                if ops::i64_gt_u(s_i64_0, 0i64) != 0 {
                                    l99 = 0i32;
                                    l100 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store8(vm, 0, l101, 0u32, l99)?;
                                    ops::i32_store8(vm, 0, l101, 1u32, l100)?;
                                    l102 = l101;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l102);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l103 = 1i32;
    l104 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l105 = s_i32_0;
    ops::i32_store8(vm, 0, l105, 0u32, l103)?;
    ops::i32_store8(vm, 0, l105, 1u32, l104)?;
    l106 = l105;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l106);
    }

    #[inline(never)]
    pub fn f_442a51990270_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l2 = s_i32_0;
    l3 = 58i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l7, 16u32, l6)?;
    l8 = l7;
    s_i64_0 = ops::i64_load(vm, 0, l0, 8u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, s_i64_0, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l10, 16u32, l2)?;
    ops::i32_store(vm, 0, l10, 20u32, l8)?;
    ops::i32_store(vm, 0, l10, 24u32, l9)?;
    l11 = l10;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l11;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
    }

    #[inline(never)]
    pub fn f_442a51990270(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_442a51990270_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1dd075e70ae8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l7, host)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l8 = 44i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 32i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l11)?;
    ops::i32_store(vm, 0, l16, 20u32, l15)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l18 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    let __t0 = l17;
    let __t1 = l18;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_1dd075e70ae8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1dd075e70ae8_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cc9daf390a3b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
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
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l14 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    l20 = l19;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, l2)?;
    ops::i32_store(vm, 0, l23, 4u32, l4)?;
    ops::i32_store(vm, 0, l23, 8u32, l6)?;
    ops::i32_store(vm, 0, l23, 12u32, l8)?;
    ops::i32_store(vm, 0, l23, 16u32, l10)?;
    ops::i32_store(vm, 0, l23, 20u32, l12)?;
    ops::i32_store(vm, 0, l23, 24u32, l14)?;
    ops::i32_store(vm, 0, l23, 28u32, l16)?;
    ops::i32_store(vm, 0, l23, 32u32, l18)?;
    ops::i32_store(vm, 0, l23, 36u32, l20)?;
    ops::i32_store(vm, 0, l23, 40u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_a6d4000cab51(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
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
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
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
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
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
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    l3 = 115i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 116i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l10 = l9;
    l11 = 97i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    l15 = 103i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 101i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    l23 = 108i64;
    l24 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    l26 = l25;
    l27 = 105i64;
    l28 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i64_store(vm, 0, l29, 0u32, l27)?;
    ops::i64_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    l31 = 110i64;
    l32 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    l34 = l33;
    l35 = 116i64;
    l36 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    l39 = 101i64;
    l40 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    l42 = l41;
    l43 = 114i64;
    l44 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    l47 = 110i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    l50 = l49;
    l51 = 97i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l54 = l53;
    l55 = 108i64;
    l56 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l57 = s_i32_0;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    l58 = l57;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 72i32, host)?;
    l59 = s_i32_0;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l59, 16u32, l6)?;
    ops::i32_store(vm, 0, l59, 20u32, l10)?;
    ops::i32_store(vm, 0, l59, 24u32, l14)?;
    ops::i32_store(vm, 0, l59, 28u32, l18)?;
    ops::i32_store(vm, 0, l59, 32u32, l22)?;
    ops::i32_store(vm, 0, l59, 36u32, l26)?;
    ops::i32_store(vm, 0, l59, 40u32, l30)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l59, 44u32, l34)?;
    ops::i32_store(vm, 0, l59, 48u32, l38)?;
    ops::i32_store(vm, 0, l59, 52u32, l42)?;
    ops::i32_store(vm, 0, l59, 56u32, l46)?;
    ops::i32_store(vm, 0, l59, 60u32, l50)?;
    ops::i32_store(vm, 0, l59, 64u32, l54)?;
    ops::i32_store(vm, 0, l59, 68u32, l58)?;
    l60 = l59;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l61 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
    l62 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l61, l62) != 0 {
            l63 = 0i32;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l63);
        } else {
        }
    }
    l64 = ops::i64_sub(l61, l62);
    l65 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l65, l62)) != 0 {
                break 'blk_2;
            }
            l66 = l2;
            l67 = ops::i64_add(l64, l65);
            s_i32_1 = ops::i32_load(vm, 0, l66, 4u32)?;
            'blk_4: {
                if ops::i64_lt_u(l67, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l68 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l66, l67, host)?;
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
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l77, 4u32)?;
                    l78 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l78, host)?;
                } else {
                    l79 = 0i64;
                    l80 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l81 = s_i32_0;
                    ops::i64_store(vm, 0, l81, 0u32, l79)?;
                    ops::i64_store(vm, 0, l81, 8u32, l80)?;
                    s_i32_0 = l81;
                }
            }
            l82 = s_i32_0;
            l83 = 65i64;
            l84 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l85 = s_i32_1;
            ops::i64_store(vm, 0, l85, 0u32, l83)?;
            ops::i64_store(vm, 0, l85, 8u32, l84)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l82, l85, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l86 = 90i64;
                    l87 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_1;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l82, l88, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l89 = 32i64;
                    l90 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_1;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l82, l91, host)?;
                } else {
                    s_i32_0 = l82;
                }
            }
            l92 = s_i32_0;
            l93 = l60;
            l94 = l65;
            s_i32_1 = ops::i32_load(vm, 0, l93, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l94, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l95 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l93, l94, host)?;
                    l96 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l97 = s_i32_0;
                    ops::i32_store8(vm, 0, l97, 0u32, l95)?;
                    ops::i32_store(vm, 0, l97, 4u32, l96)?;
                    s_i32_0 = l97;
                } else {
                    l98 = 0i32;
                    l99 = 0i64;
                    l100 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l101 = s_i32_0;
                    ops::i64_store(vm, 0, l101, 0u32, l99)?;
                    ops::i64_store(vm, 0, l101, 8u32, l100)?;
                    l102 = l101;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store8(vm, 0, l103, 0u32, l98)?;
                    ops::i32_store(vm, 0, l103, 4u32, l102)?;
                    s_i32_0 = l103;
                }
            }
            l104 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l104, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l105, host)?;
                } else {
                    l106 = 1i64;
                    l107 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l108 = s_i32_0;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    s_i32_0 = l108;
                }
            }
            l109 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l92, l109, host)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l110 = 0i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l110);
                } else {
                }
            }
            l65 = ops::i64_add(l65, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l111 = 1i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l111);
    }

    #[inline(never)]
    pub fn f_71ad2537af94_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 23i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
                    l5 = s_i32_0;
                    l6 = l5;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    let __t0 = l6;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t0);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                            l7 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                            l8 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t1 = l8;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t1);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
                            l9 = s_i32_0;
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 24i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                    l10 = s_i32_0;
                    l11 = l10;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                            l12 = s_i32_0;
                            l13 = l12;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            let __t2 = l13;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t2);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
                            'blk_6: {
                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
                                    l14 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                                    l15 = s_i32_0;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t3 = l15;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 1usize, __t3);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
                                    l16 = s_i32_0;
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l19 = s_i32_0;
                    l20 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l20, l19) != 0 {
                                break 'blk_7;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                            l21 = s_i32_0;
                            'blk_9: {
                                vm.enter_call()?;
                                let __call_res = Self::f_71ad2537af94(vm, dispatch, g_map, c_map, l21, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                'blk_10: {
                                    if s_i32_0 != 0 {
                                        l22 = 1i32;
                                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
                                    } else {
                                    }
                                }
                            }
                            l20 = ops::i32_add(l20, 1i32);
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l23 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
    }

    #[inline(never)]
    pub fn f_71ad2537af94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_71ad2537af94_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ea5c40b926c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 0i32;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l12)?;
    ops::i32_store(vm, 0, l22, 4u32, l21)?;
    l23 = l22;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_0b206c4bbc28(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        l9 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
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
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_4a1cd9bc848a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l24: i64 = 0i64;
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        l9 = l7;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 0i32;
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
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    l21 = l20;
    l22 = 0i32;
    l23 = 0i32;
    l24 = 0i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l28 = s_i32_0;
    ops::i32_store8(vm, 0, l28, 0u32, l23)?;
    ops::i32_store(vm, 0, l28, 4u32, l27)?;
    l29 = l28;
    l30 = 0i64;
    l31 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i64_store(vm, 0, l32, 0u32, l30)?;
    ops::i64_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l17)?;
    ops::i32_store(vm, 0, l34, 4u32, l19)?;
    ops::i32_store(vm, 0, l34, 8u32, l21)?;
    ops::i32_store8(vm, 0, l34, 12u32, l22)?;
    ops::i32_store(vm, 0, l34, 16u32, l29)?;
    ops::i32_store(vm, 0, l34, 20u32, l33)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l36 = s_i32_0;
    ops::i32_store8(vm, 0, l36, 0u32, l12)?;
    ops::i32_store(vm, 0, l36, 4u32, l35)?;
    l37 = l36;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_50ae8b7d9dbf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l66: i64 = 0i64;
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
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l8 = 1i32;
                        l9 = l7;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l10 = s_i32_0;
                        ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                        ops::i32_store(vm, 0, l10, 4u32, l9)?;
                        l11 = l10;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l11);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l12 = 0i32;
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
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    l20 = 0i32;
    l21 = 0i32;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    l24 = l23;
    l25 = 0i64;
    l26 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    l28 = l27;
    l29 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l29)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    l35 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, l33)?;
    ops::i32_store(vm, 0, l36, 4u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, l22)?;
    ops::i32_store(vm, 0, l38, 4u32, l24)?;
    ops::i32_store(vm, 0, l38, 8u32, l28)?;
    ops::i32_store(vm, 0, l38, 12u32, l37)?;
    l39 = l38;
    l40 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    l42 = l41;
    l43 = 0i64;
    l44 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    l46 = l45;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l47)?;
    ops::i32_store(vm, 0, l50, 4u32, l49)?;
    l51 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
    ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
    l53 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l54 = s_i32_0;
    ops::i32_store(vm, 0, l54, 0u32, l51)?;
    ops::i32_store(vm, 0, l54, 4u32, l53)?;
    l55 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, l40)?;
    ops::i32_store(vm, 0, l56, 4u32, l42)?;
    ops::i32_store(vm, 0, l56, 8u32, l46)?;
    ops::i32_store(vm, 0, l56, 12u32, l55)?;
    l57 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l58 = s_i32_0;
    ops::i32_store(vm, 0, l58, 0u32, l21)?;
    ops::i32_store(vm, 0, l58, 4u32, l39)?;
    ops::i32_store(vm, 0, l58, 8u32, l57)?;
    l59 = l58;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l60 = s_i32_0;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    l61 = l60;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l62 = s_i32_0;
    ops::i32_store(vm, 0, l62, 0u32, l59)?;
    ops::i32_store(vm, 0, l62, 4u32, l61)?;
    l63 = l62;
    l64 = 0i32;
    l65 = 0i32;
    l66 = 0i64;
    l67 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l70 = s_i32_0;
    ops::i32_store8(vm, 0, l70, 0u32, l65)?;
    ops::i32_store(vm, 0, l70, 4u32, l69)?;
    l71 = l70;
    l72 = 0i64;
    l73 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    l75 = l74;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, l17)?;
    ops::i32_store(vm, 0, l76, 4u32, l19)?;
    ops::i32_store8(vm, 0, l76, 8u32, l20)?;
    ops::i32_store(vm, 0, l76, 12u32, l63)?;
    ops::i32_store8(vm, 0, l76, 16u32, l64)?;
    ops::i32_store(vm, 0, l76, 20u32, l71)?;
    ops::i32_store(vm, 0, l76, 24u32, l75)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l78 = s_i32_0;
    ops::i32_store8(vm, 0, l78, 0u32, l12)?;
    ops::i32_store(vm, 0, l78, 4u32, l77)?;
    l79 = l78;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l79);
    }

    #[inline(never)]
    pub fn f_a0d31afe4a5f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut l16: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 23i32;
    l3 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    l6 = 0i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
    l10 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, l3)?;
    ops::i32_store(vm, 0, l11, 4u32, l5)?;
    ops::i32_store(vm, 0, l11, 8u32, l9)?;
    ops::i32_store(vm, 0, l11, 12u32, l10)?;
    l12 = l11;
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    l16 = 0i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    l20 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l20)?;
    ops::i32_store(vm, 0, l23, 4u32, l22)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    l28 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l13)?;
    ops::i32_store(vm, 0, l29, 4u32, l15)?;
    ops::i32_store(vm, 0, l29, 8u32, l19)?;
    ops::i32_store(vm, 0, l29, 12u32, l28)?;
    l30 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, l2)?;
    ops::i32_store(vm, 0, l31, 4u32, l12)?;
    ops::i32_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    l34 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, l32)?;
    ops::i32_store(vm, 0, l35, 4u32, l34)?;
    l36 = l35;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_05d9daf3288d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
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
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    l2 = 24i32;
    l3 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    l6 = 0i64;
    l7 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    l9 = l8;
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l16 = l15;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, l14)?;
    ops::i32_store(vm, 0, l17, 4u32, l16)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l3)?;
    ops::i32_store(vm, 0, l19, 4u32, l5)?;
    ops::i32_store(vm, 0, l19, 8u32, l9)?;
    ops::i32_store(vm, 0, l19, 12u32, l18)?;
    l20 = l19;
    l21 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    l24 = 0i64;
    l25 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    l27 = l26;
    l28 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l29 = s_i32_0;
    ops::i32_store(vm, 0, l29, 0u32, l21)?;
    ops::i32_store(vm, 0, l29, 4u32, l23)?;
    ops::i32_store(vm, 0, l29, 8u32, l27)?;
    ops::i32_store(vm, 0, l29, 12u32, l28)?;
    l30 = l29;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, l2)?;
    ops::i32_store(vm, 0, l31, 4u32, l20)?;
    ops::i32_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    l34 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, l32)?;
    ops::i32_store(vm, 0, l35, 4u32, l34)?;
    l36 = l35;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l36);
    }

}
