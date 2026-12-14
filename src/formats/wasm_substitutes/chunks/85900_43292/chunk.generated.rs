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

//! Generated native Rust WebAssembly substitute chunk `85900_43292`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_57792de96fe5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = 0i64;
    let mut l1: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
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
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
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
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i64 = 0i64;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
    let mut l150: i64 = 0i64;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i64 = 0i64;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i64 = 0i64;
    let mut l165: i64 = 0i64;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i64 = 0i64;
    let mut l171: i64 = 0i64;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i64 = 0i64;
    let mut l187: i32 = 0i32;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i64 = 0i64;
    let mut l192: i64 = 0i64;
    let mut l193: i32 = 0i32;
    let mut l194: i64 = 0i64;
    let mut l195: i64 = 0i64;
    let mut l196: i32 = 0i32;
    let mut l197: i64 = 0i64;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i64 = 0i64;
    let mut l201: i64 = 0i64;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i64 = 0i64;
    let mut l207: i64 = 0i64;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i64 = 0i64;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
    let mut l216: i64 = 0i64;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i64 = 0i64;
    let mut l231: i64 = 0i64;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i32 = 0i32;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i64 = 0i64;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i64 = 0i64;
    let mut l244: i32 = 0i32;
    let mut l245: i64 = 0i64;
    let mut l246: i64 = 0i64;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i64 = 0i64;
    let mut l252: i64 = 0i64;
    let mut l253: i32 = 0i32;
    let mut l254: i64 = 0i64;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i64 = 0i64;
    let mut l258: i64 = 0i64;
    let mut l259: i32 = 0i32;
    let mut l260: i64 = 0i64;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i64 = 0i64;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i64 = 0i64;
    let mut l267: i64 = 0i64;
    let mut l268: i32 = 0i32;
    let mut l269: i64 = 0i64;
    let mut l270: i64 = 0i64;
    let mut l271: i32 = 0i32;
    let mut l272: i64 = 0i64;
    let mut l273: i64 = 0i64;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i64 = 0i64;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i64 = 0i64;
    let mut l280: i32 = 0i32;
    let mut l281: i64 = 0i64;
    let mut l282: i64 = 0i64;
    let mut l283: i32 = 0i32;
    let mut l284: i64 = 0i64;
    let mut l285: i64 = 0i64;
    let mut l286: i32 = 0i32;
    let mut l287: i64 = 0i64;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i64 = 0i64;
    let mut l291: i64 = 0i64;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i64 = 0i64;
    let mut l295: i32 = 0i32;
    let mut l296: i64 = 0i64;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i64 = 0i64;
    let mut l301: i32 = 0i32;
    let mut l302: i64 = 0i64;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i64 = 0i64;
    let mut l306: i64 = 0i64;
    let mut l307: i32 = 0i32;
    let mut l308: i64 = 0i64;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i64 = 0i64;
    let mut l312: i64 = 0i64;
    let mut l313: i32 = 0i32;
    let mut l314: i64 = 0i64;
    let mut l315: i64 = 0i64;
    let mut l316: i32 = 0i32;
    let mut l317: i64 = 0i64;
    let mut l318: i64 = 0i64;
    let mut l319: i32 = 0i32;
    let mut l320: i64 = 0i64;
    let mut l321: i64 = 0i64;
    let mut l322: i32 = 0i32;
    let mut l323: i64 = 0i64;
    let mut l324: i64 = 0i64;
    let mut l325: i32 = 0i32;
    let mut l326: i64 = 0i64;
    let mut l327: i64 = 0i64;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i64 = 0i64;
    let mut l331: i32 = 0i32;
    let mut l332: i64 = 0i64;
    let mut l333: i64 = 0i64;
    let mut l334: i32 = 0i32;
    let mut l335: i64 = 0i64;
    let mut l336: i64 = 0i64;
    let mut l337: i32 = 0i32;
    let mut l338: i64 = 0i64;
    let mut l339: i64 = 0i64;
    let mut l340: i32 = 0i32;
    let mut l341: i64 = 0i64;
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i64 = 0i64;
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i64 = 0i64;
    let mut l348: i64 = 0i64;
    let mut l349: i32 = 0i32;
    let mut l350: i64 = 0i64;
    let mut l351: i64 = 0i64;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
    let mut l357: i64 = 0i64;
    let mut l358: i32 = 0i32;
    let mut l359: i64 = 0i64;
    let mut l360: i64 = 0i64;
    let mut l361: i32 = 0i32;
    let mut l362: i64 = 0i64;
    let mut l363: i64 = 0i64;
    let mut l364: i32 = 0i32;
    let mut l365: i64 = 0i64;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i64 = 0i64;
    let mut l369: i64 = 0i64;
    let mut l370: i32 = 0i32;
    let mut l371: i64 = 0i64;
    let mut l372: i64 = 0i64;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i64 = 0i64;
    let mut l376: i32 = 0i32;
    let mut l377: i64 = 0i64;
    let mut l378: i64 = 0i64;
    let mut l379: i32 = 0i32;
    let mut l380: i64 = 0i64;
    let mut l381: i64 = 0i64;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i64 = 0i64;
    let mut l385: i32 = 0i32;
    let mut l386: i64 = 0i64;
    let mut l387: i64 = 0i64;
    let mut l388: i32 = 0i32;
    let mut l389: i64 = 0i64;
    let mut l390: i64 = 0i64;
    let mut l391: i32 = 0i32;
    let mut l392: i64 = 0i64;
    let mut l393: i64 = 0i64;
    let mut l394: i32 = 0i32;
    let mut l395: i64 = 0i64;
    let mut l396: i64 = 0i64;
    let mut l397: i32 = 0i32;
    let mut l398: i64 = 0i64;
    let mut l399: i64 = 0i64;
    let mut l400: i32 = 0i32;
    let mut l401: i64 = 0i64;
    let mut l402: i64 = 0i64;
    let mut l403: i32 = 0i32;
    let mut l404: i64 = 0i64;
    let mut l405: i64 = 0i64;
    let mut l406: i32 = 0i32;
    let mut l407: i64 = 0i64;
    let mut l408: i64 = 0i64;
    let mut l409: i32 = 0i32;
    let mut l410: i64 = 0i64;
    let mut l411: i64 = 0i64;
    let mut l412: i32 = 0i32;
    let mut l413: i64 = 0i64;
    let mut l414: i64 = 0i64;
    let mut l415: i32 = 0i32;
    let mut l416: i64 = 0i64;
    let mut l417: i64 = 0i64;
    let mut l418: i32 = 0i32;
    let mut l419: i64 = 0i64;
    let mut l420: i64 = 0i64;
    let mut l421: i32 = 0i32;
    let mut l422: i64 = 0i64;
    let mut l423: i64 = 0i64;
    let mut l424: i32 = 0i32;
    let mut l425: i64 = 0i64;
    let mut l426: i64 = 0i64;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
    let mut l429: i64 = 0i64;
    let mut l430: i32 = 0i32;
    let mut l431: i64 = 0i64;
    let mut l432: i64 = 0i64;
    let mut l433: i32 = 0i32;
    let mut l434: i64 = 0i64;
    let mut l435: i64 = 0i64;
    let mut l436: i32 = 0i32;
    let mut l437: i64 = 0i64;
    let mut l438: i64 = 0i64;
    let mut l439: i32 = 0i32;
    let mut l440: i64 = 0i64;
    let mut l441: i64 = 0i64;
    let mut l442: i32 = 0i32;
    let mut l443: i64 = 0i64;
    let mut l444: i64 = 0i64;
    let mut l445: i32 = 0i32;
    let mut l446: i64 = 0i64;
    let mut l447: i64 = 0i64;
    let mut l448: i32 = 0i32;
    let mut l449: i64 = 0i64;
    let mut l450: i64 = 0i64;
    let mut l451: i32 = 0i32;
    let mut l452: i64 = 0i64;
    let mut l453: i64 = 0i64;
    let mut l454: i32 = 0i32;
    let mut l455: i64 = 0i64;
    let mut l456: i64 = 0i64;
    let mut l457: i32 = 0i32;
    let mut l458: i64 = 0i64;
    let mut l459: i64 = 0i64;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
    let mut l462: i64 = 0i64;
    let mut l463: i32 = 0i32;
    let mut l464: i64 = 0i64;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i64 = 0i64;
    let mut l468: i64 = 0i64;
    let mut l469: i32 = 0i32;
    let mut l470: i64 = 0i64;
    let mut l471: i64 = 0i64;
    let mut l472: i32 = 0i32;
    let mut l473: i64 = 0i64;
    let mut l474: i64 = 0i64;
    let mut l475: i32 = 0i32;
    let mut l476: i64 = 0i64;
    let mut l477: i64 = 0i64;
    let mut l478: i32 = 0i32;
    let mut l479: i64 = 0i64;
    let mut l480: i64 = 0i64;
    let mut l481: i32 = 0i32;
    let mut l482: i64 = 0i64;
    let mut l483: i64 = 0i64;
    let mut l484: i32 = 0i32;
    let mut l485: i64 = 0i64;
    let mut l486: i64 = 0i64;
    let mut l487: i32 = 0i32;
    let mut l488: i64 = 0i64;
    let mut l489: i64 = 0i64;
    let mut l490: i32 = 0i32;
    let mut l491: i64 = 0i64;
    let mut l492: i64 = 0i64;
    let mut l493: i32 = 0i32;
    let mut l494: i64 = 0i64;
    let mut l495: i64 = 0i64;
    let mut l496: i32 = 0i32;
    let mut l497: i64 = 0i64;
    let mut l498: i64 = 0i64;
    let mut l499: i32 = 0i32;
    let mut l500: i64 = 0i64;
    let mut l501: i64 = 0i64;
    let mut l502: i32 = 0i32;
    let mut l503: i64 = 0i64;
    let mut l504: i64 = 0i64;
    let mut l505: i32 = 0i32;
    let mut l506: i64 = 0i64;
    let mut l507: i64 = 0i64;
    let mut l508: i32 = 0i32;
    let mut l509: i64 = 0i64;
    let mut l510: i64 = 0i64;
    let mut l511: i32 = 0i32;
    let mut l512: i64 = 0i64;
    let mut l513: i64 = 0i64;
    let mut l514: i32 = 0i32;
    let mut l515: i64 = 0i64;
    let mut l516: i64 = 0i64;
    let mut l517: i32 = 0i32;
    let mut l518: i64 = 0i64;
    let mut l519: i64 = 0i64;
    let mut l520: i32 = 0i32;
    let mut l521: i64 = 0i64;
    let mut l522: i64 = 0i64;
    let mut l523: i32 = 0i32;
    let mut l524: i64 = 0i64;
    let mut l525: i64 = 0i64;
    let mut l526: i32 = 0i32;
    let mut l527: i64 = 0i64;
    let mut l528: i64 = 0i64;
    let mut l529: i32 = 0i32;
    let mut l530: i64 = 0i64;
    let mut l531: i64 = 0i64;
    let mut l532: i32 = 0i32;
    let mut l533: i64 = 0i64;
    let mut l534: i64 = 0i64;
    let mut l535: i32 = 0i32;
    let mut l536: i64 = 0i64;
    let mut l537: i64 = 0i64;
    let mut l538: i32 = 0i32;
    let mut l539: i64 = 0i64;
    let mut l540: i64 = 0i64;
    let mut l541: i32 = 0i32;
    let mut l542: i64 = 0i64;
    let mut l543: i64 = 0i64;
    let mut l544: i32 = 0i32;
    let mut l545: i64 = 0i64;
    let mut l546: i64 = 0i64;
    let mut l547: i32 = 0i32;
    let mut l548: i64 = 0i64;
    let mut l549: i64 = 0i64;
    let mut l550: i32 = 0i32;
    let mut l551: i64 = 0i64;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i64 = 0i64;
    let mut l555: i64 = 0i64;
    let mut l556: i32 = 0i32;
    let mut l557: i64 = 0i64;
    let mut l558: i64 = 0i64;
    let mut l559: i32 = 0i32;
    let mut l560: i64 = 0i64;
    let mut l561: i64 = 0i64;
    let mut l562: i32 = 0i32;
    let mut l563: i64 = 0i64;
    let mut l564: i64 = 0i64;
    let mut l565: i32 = 0i32;
    let mut l566: i64 = 0i64;
    let mut l567: i64 = 0i64;
    let mut l568: i32 = 0i32;
    let mut l569: i64 = 0i64;
    let mut l570: i64 = 0i64;
    let mut l571: i32 = 0i32;
    let mut l572: i64 = 0i64;
    let mut l573: i64 = 0i64;
    let mut l574: i32 = 0i32;
    let mut l575: i64 = 0i64;
    let mut l576: i64 = 0i64;
    let mut l577: i32 = 0i32;
    let mut l578: i64 = 0i64;
    let mut l579: i64 = 0i64;
    let mut l580: i32 = 0i32;
    let mut l581: i64 = 0i64;
    let mut l582: i64 = 0i64;
    let mut l583: i32 = 0i32;
    let mut l584: i64 = 0i64;
    let mut l585: i64 = 0i64;
    let mut l586: i32 = 0i32;
    let mut l587: i64 = 0i64;
    let mut l588: i64 = 0i64;
    let mut l589: i32 = 0i32;
    let mut l590: i64 = 0i64;
    let mut l591: i64 = 0i64;
    let mut l592: i32 = 0i32;
    let mut l593: i64 = 0i64;
    let mut l594: i64 = 0i64;
    let mut l595: i32 = 0i32;
    let mut l596: i64 = 0i64;
    let mut l597: i64 = 0i64;
    let mut l598: i32 = 0i32;
    let mut l599: i64 = 0i64;
    let mut l600: i64 = 0i64;
    let mut l601: i32 = 0i32;
    let mut l602: i64 = 0i64;
    let mut l603: i64 = 0i64;
    let mut l604: i32 = 0i32;
    let mut l605: i64 = 0i64;
    let mut l606: i64 = 0i64;
    let mut l607: i32 = 0i32;
    let mut l608: i64 = 0i64;
    let mut l609: i64 = 0i64;
    let mut l610: i32 = 0i32;
    let mut l611: i64 = 0i64;
    let mut l612: i64 = 0i64;
    let mut l613: i32 = 0i32;
    let mut l614: i64 = 0i64;
    let mut l615: i64 = 0i64;
    let mut l616: i32 = 0i32;
    let mut l617: i64 = 0i64;
    let mut l618: i64 = 0i64;
    let mut l619: i32 = 0i32;
    let mut l620: i64 = 0i64;
    let mut l621: i64 = 0i64;
    let mut l622: i32 = 0i32;
    let mut l623: i64 = 0i64;
    let mut l624: i64 = 0i64;
    let mut l625: i32 = 0i32;
    let mut l626: i64 = 0i64;
    let mut l627: i64 = 0i64;
    let mut l628: i32 = 0i32;
    let mut l629: i64 = 0i64;
    let mut l630: i64 = 0i64;
    let mut l631: i32 = 0i32;
    let mut l632: i64 = 0i64;
    let mut l633: i64 = 0i64;
    let mut l634: i32 = 0i32;
    let mut l635: i64 = 0i64;
    let mut l636: i64 = 0i64;
    let mut l637: i32 = 0i32;
    let mut l638: i64 = 0i64;
    let mut l639: i64 = 0i64;
    let mut l640: i32 = 0i32;
    let mut l641: i64 = 0i64;
    let mut l642: i64 = 0i64;
    let mut l643: i32 = 0i32;
    let mut l644: i64 = 0i64;
    let mut l645: i64 = 0i64;
    let mut l646: i32 = 0i32;
    let mut l647: i64 = 0i64;
    let mut l648: i64 = 0i64;
    let mut l649: i32 = 0i32;
    let mut l650: i64 = 0i64;
    let mut l651: i64 = 0i64;
    let mut l652: i32 = 0i32;
    let mut l653: i64 = 0i64;
    let mut l654: i64 = 0i64;
    let mut l655: i32 = 0i32;
    let mut l656: i64 = 0i64;
    let mut l657: i64 = 0i64;
    let mut l658: i32 = 0i32;
    let mut l659: i64 = 0i64;
    let mut l660: i64 = 0i64;
    let mut l661: i32 = 0i32;
    let mut l662: i64 = 0i64;
    let mut l663: i64 = 0i64;
    let mut l664: i32 = 0i32;
    let mut l665: i64 = 0i64;
    let mut l666: i64 = 0i64;
    let mut l667: i32 = 0i32;
    let mut l668: i64 = 0i64;
    let mut l669: i64 = 0i64;
    let mut l670: i32 = 0i32;
    let mut l671: i64 = 0i64;
    let mut l672: i64 = 0i64;
    let mut l673: i32 = 0i32;
    let mut l674: i64 = 0i64;
    let mut l675: i64 = 0i64;
    let mut l676: i32 = 0i32;
    let mut l677: i64 = 0i64;
    let mut l678: i64 = 0i64;
    let mut l679: i32 = 0i32;
    let mut l680: i64 = 0i64;
    let mut l681: i64 = 0i64;
    let mut l682: i32 = 0i32;
    let mut l683: i64 = 0i64;
    let mut l684: i64 = 0i64;
    let mut l685: i32 = 0i32;
    let mut l686: i64 = 0i64;
    let mut l687: i64 = 0i64;
    let mut l688: i32 = 0i32;
    let mut l689: i64 = 0i64;
    let mut l690: i64 = 0i64;
    let mut l691: i32 = 0i32;
    let mut l692: i64 = 0i64;
    let mut l693: i64 = 0i64;
    let mut l694: i32 = 0i32;
    let mut l695: i64 = 0i64;
    let mut l696: i64 = 0i64;
    let mut l697: i32 = 0i32;
    let mut l698: i64 = 0i64;
    let mut l699: i64 = 0i64;
    let mut l700: i32 = 0i32;
    let mut l701: i64 = 0i64;
    let mut l702: i64 = 0i64;
    let mut l703: i32 = 0i32;
    let mut l704: i64 = 0i64;
    let mut l705: i64 = 0i64;
    let mut l706: i32 = 0i32;
    let mut l707: i64 = 0i64;
    let mut l708: i64 = 0i64;
    let mut l709: i32 = 0i32;
    let mut l710: i64 = 0i64;
    let mut l711: i64 = 0i64;
    let mut l712: i32 = 0i32;
    let mut l713: i64 = 0i64;
    let mut l714: i64 = 0i64;
    let mut l715: i32 = 0i32;
    let mut l716: i64 = 0i64;
    let mut l717: i64 = 0i64;
    let mut l718: i32 = 0i32;
    let mut l719: i64 = 0i64;
    let mut l720: i64 = 0i64;
    let mut l721: i32 = 0i32;
    let mut l722: i64 = 0i64;
    let mut l723: i64 = 0i64;
    let mut l724: i32 = 0i32;
    let mut l725: i64 = 0i64;
    let mut l726: i64 = 0i64;
    let mut l727: i32 = 0i32;
    let mut l728: i64 = 0i64;
    let mut l729: i64 = 0i64;
    let mut l730: i32 = 0i32;
    let mut l731: i64 = 0i64;
    let mut l732: i64 = 0i64;
    let mut l733: i32 = 0i32;
    let mut l734: i64 = 0i64;
    let mut l735: i64 = 0i64;
    let mut l736: i32 = 0i32;
    let mut l737: i64 = 0i64;
    let mut l738: i64 = 0i64;
    let mut l739: i32 = 0i32;
    let mut l740: i64 = 0i64;
    let mut l741: i64 = 0i64;
    let mut l742: i32 = 0i32;
    let mut l743: i64 = 0i64;
    let mut l744: i64 = 0i64;
    let mut l745: i32 = 0i32;
    let mut l746: i64 = 0i64;
    let mut l747: i64 = 0i64;
    let mut l748: i32 = 0i32;
    let mut l749: i64 = 0i64;
    let mut l750: i64 = 0i64;
    let mut l751: i32 = 0i32;
    let mut l752: i64 = 0i64;
    let mut l753: i64 = 0i64;
    let mut l754: i32 = 0i32;
    let mut l755: i64 = 0i64;
    let mut l756: i64 = 0i64;
    let mut l757: i32 = 0i32;
    let mut l758: i64 = 0i64;
    let mut l759: i64 = 0i64;
    let mut l760: i32 = 0i32;
    let mut l761: i64 = 0i64;
    let mut l762: i64 = 0i64;
    let mut l763: i32 = 0i32;
    let mut l764: i64 = 0i64;
    let mut l765: i64 = 0i64;
    let mut l766: i32 = 0i32;
    let mut l767: i64 = 0i64;
    let mut l768: i64 = 0i64;
    let mut l769: i32 = 0i32;
    let mut l770: i64 = 0i64;
    let mut l771: i64 = 0i64;
    let mut l772: i32 = 0i32;
    let mut l773: i64 = 0i64;
    let mut l774: i64 = 0i64;
    let mut l775: i32 = 0i32;
    let mut l776: i64 = 0i64;
    let mut l777: i64 = 0i64;
    let mut l778: i32 = 0i32;
    let mut l779: i64 = 0i64;
    let mut l780: i64 = 0i64;
    let mut l781: i32 = 0i32;
    let mut l782: i64 = 0i64;
    let mut l783: i64 = 0i64;
    let mut l784: i32 = 0i32;
    let mut l785: i64 = 0i64;
    let mut l786: i64 = 0i64;
    let mut l787: i32 = 0i32;
    let mut l788: i64 = 0i64;
    let mut l789: i64 = 0i64;
    let mut l790: i32 = 0i32;
    let mut l791: i64 = 0i64;
    let mut l792: i64 = 0i64;
    let mut l793: i32 = 0i32;
    let mut l794: i64 = 0i64;
    let mut l795: i64 = 0i64;
    let mut l796: i32 = 0i32;
    let mut l797: i64 = 0i64;
    let mut l798: i64 = 0i64;
    let mut l799: i32 = 0i32;
    let mut l800: i64 = 0i64;
    let mut l801: i64 = 0i64;
    let mut l802: i32 = 0i32;
    let mut l803: i64 = 0i64;
    let mut l804: i64 = 0i64;
    let mut l805: i32 = 0i32;
    let mut l806: i64 = 0i64;
    let mut l807: i64 = 0i64;
    let mut l808: i32 = 0i32;
    let mut l809: i64 = 0i64;
    let mut l810: i64 = 0i64;
    let mut l811: i32 = 0i32;
    let mut l812: i64 = 0i64;
    let mut l813: i64 = 0i64;
    let mut l814: i32 = 0i32;
    let mut l815: i64 = 0i64;
    let mut l816: i64 = 0i64;
    let mut l817: i32 = 0i32;
    let mut l818: i64 = 0i64;
    let mut l819: i64 = 0i64;
    let mut l820: i32 = 0i32;
    let mut l821: i64 = 0i64;
    let mut l822: i64 = 0i64;
    let mut l823: i32 = 0i32;
    let mut l824: i64 = 0i64;
    let mut l825: i64 = 0i64;
    let mut l826: i32 = 0i32;
    let mut l827: i64 = 0i64;
    let mut l828: i64 = 0i64;
    let mut l829: i32 = 0i32;
    let mut l830: i64 = 0i64;
    let mut l831: i64 = 0i64;
    let mut l832: i32 = 0i32;
    let mut l833: i64 = 0i64;
    let mut l834: i64 = 0i64;
    let mut l835: i32 = 0i32;
    let mut l836: i64 = 0i64;
    let mut l837: i64 = 0i64;
    let mut l838: i32 = 0i32;
    let mut l839: i64 = 0i64;
    let mut l840: i64 = 0i64;
    let mut l841: i32 = 0i32;
    let mut l842: i64 = 0i64;
    let mut l843: i64 = 0i64;
    let mut l844: i32 = 0i32;
    let mut l845: i64 = 0i64;
    let mut l846: i64 = 0i64;
    let mut l847: i32 = 0i32;
    let mut l848: i64 = 0i64;
    let mut l849: i64 = 0i64;
    let mut l850: i32 = 0i32;
    let mut l851: i64 = 0i64;
    let mut l852: i64 = 0i64;
    let mut l853: i32 = 0i32;
    let mut l854: i64 = 0i64;
    let mut l855: i64 = 0i64;
    let mut l856: i32 = 0i32;
    let mut l857: i64 = 0i64;
    let mut l858: i64 = 0i64;
    let mut l859: i32 = 0i32;
    let mut l860: i64 = 0i64;
    let mut l861: i64 = 0i64;
    let mut l862: i32 = 0i32;
    let mut l863: i64 = 0i64;
    let mut l864: i64 = 0i64;
    let mut l865: i32 = 0i32;
    let mut l866: i64 = 0i64;
    let mut l867: i64 = 0i64;
    let mut l868: i32 = 0i32;
    let mut l869: i64 = 0i64;
    let mut l870: i64 = 0i64;
    let mut l871: i32 = 0i32;
    let mut l872: i64 = 0i64;
    let mut l873: i64 = 0i64;
    let mut l874: i32 = 0i32;
    let mut l875: i64 = 0i64;
    let mut l876: i64 = 0i64;
    let mut l877: i32 = 0i32;
    let mut l878: i64 = 0i64;
    let mut l879: i64 = 0i64;
    let mut l880: i32 = 0i32;
    let mut l881: i64 = 0i64;
    let mut l882: i64 = 0i64;
    let mut l883: i32 = 0i32;
    let mut l884: i64 = 0i64;
    let mut l885: i64 = 0i64;
    let mut l886: i32 = 0i32;
    let mut l887: i64 = 0i64;
    let mut l888: i64 = 0i64;
    let mut l889: i32 = 0i32;
    let mut l890: i64 = 0i64;
    let mut l891: i64 = 0i64;
    let mut l892: i32 = 0i32;
    let mut l893: i64 = 0i64;
    let mut l894: i64 = 0i64;
    let mut l895: i32 = 0i32;
    let mut l896: i64 = 0i64;
    let mut l897: i64 = 0i64;
    let mut l898: i32 = 0i32;
    let mut l899: i64 = 0i64;
    let mut l900: i64 = 0i64;
    let mut l901: i32 = 0i32;
    let mut l902: i64 = 0i64;
    let mut l903: i64 = 0i64;
    let mut l904: i32 = 0i32;
    let mut l905: i64 = 0i64;
    let mut l906: i64 = 0i64;
    let mut l907: i32 = 0i32;
    let mut l908: i64 = 0i64;
    let mut l909: i64 = 0i64;
    let mut l910: i32 = 0i32;
    let mut l911: i64 = 0i64;
    let mut l912: i64 = 0i64;
    let mut l913: i32 = 0i32;
    let mut l914: i64 = 0i64;
    let mut l915: i64 = 0i64;
    let mut l916: i32 = 0i32;
    let mut l917: i64 = 0i64;
    let mut l918: i64 = 0i64;
    let mut l919: i32 = 0i32;
    let mut l920: i64 = 0i64;
    let mut l921: i64 = 0i64;
    let mut l922: i32 = 0i32;
    let mut l923: i64 = 0i64;
    let mut l924: i64 = 0i64;
    let mut l925: i32 = 0i32;
    let mut l926: i64 = 0i64;
    let mut l927: i64 = 0i64;
    let mut l928: i32 = 0i32;
    let mut l929: i64 = 0i64;
    let mut l930: i64 = 0i64;
    let mut l931: i32 = 0i32;
    let mut l932: i64 = 0i64;
    let mut l933: i64 = 0i64;
    let mut l934: i32 = 0i32;
    let mut l935: i64 = 0i64;
    let mut l936: i64 = 0i64;
    let mut l937: i32 = 0i32;
    let mut l938: i64 = 0i64;
    let mut l939: i64 = 0i64;
    let mut l940: i32 = 0i32;
    let mut l941: i64 = 0i64;
    let mut l942: i64 = 0i64;
    let mut l943: i32 = 0i32;
    let mut l944: i64 = 0i64;
    let mut l945: i64 = 0i64;
    let mut l946: i32 = 0i32;
    let mut l947: i64 = 0i64;
    let mut l948: i64 = 0i64;
    let mut l949: i32 = 0i32;
    let mut l950: i64 = 0i64;
    let mut l951: i64 = 0i64;
    let mut l952: i32 = 0i32;
    let mut l953: i64 = 0i64;
    let mut l954: i64 = 0i64;
    let mut l955: i32 = 0i32;
    let mut l956: i64 = 0i64;
    let mut l957: i64 = 0i64;
    let mut l958: i32 = 0i32;
    let mut l959: i64 = 0i64;
    let mut l960: i64 = 0i64;
    let mut l961: i32 = 0i32;
    let mut l962: i64 = 0i64;
    let mut l963: i64 = 0i64;
    let mut l964: i32 = 0i32;
    let mut l965: i64 = 0i64;
    let mut l966: i64 = 0i64;
    let mut l967: i32 = 0i32;
    let mut l968: i64 = 0i64;
    let mut l969: i64 = 0i64;
    let mut l970: i32 = 0i32;
    let mut l971: i64 = 0i64;
    let mut l972: i64 = 0i64;
    let mut l973: i32 = 0i32;
    let mut l974: i64 = 0i64;
    let mut l975: i64 = 0i64;
    let mut l976: i32 = 0i32;
    let mut l977: i64 = 0i64;
    let mut l978: i64 = 0i64;
    let mut l979: i32 = 0i32;
    let mut l980: i64 = 0i64;
    let mut l981: i64 = 0i64;
    let mut l982: i32 = 0i32;
    let mut l983: i64 = 0i64;
    let mut l984: i64 = 0i64;
    let mut l985: i32 = 0i32;
    let mut l986: i64 = 0i64;
    let mut l987: i64 = 0i64;
    let mut l988: i32 = 0i32;
    let mut l989: i64 = 0i64;
    let mut l990: i64 = 0i64;
    let mut l991: i32 = 0i32;
    let mut l992: i64 = 0i64;
    let mut l993: i64 = 0i64;
    let mut l994: i32 = 0i32;
    let mut l995: i64 = 0i64;
    let mut l996: i64 = 0i64;
    let mut l997: i32 = 0i32;
    let mut l998: i64 = 0i64;
    let mut l999: i64 = 0i64;
    let mut l1000: i32 = 0i32;
    let mut l1001: i64 = 0i64;
    let mut l1002: i64 = 0i64;
    let mut l1003: i32 = 0i32;
    let mut l1004: i64 = 0i64;
    let mut l1005: i64 = 0i64;
    let mut l1006: i32 = 0i32;
    let mut l1007: i64 = 0i64;
    let mut l1008: i64 = 0i64;
    let mut l1009: i32 = 0i32;
    let mut l1010: i64 = 0i64;
    let mut l1011: i64 = 0i64;
    let mut l1012: i32 = 0i32;
    let mut l1013: i64 = 0i64;
    let mut l1014: i64 = 0i64;
    let mut l1015: i32 = 0i32;
    let mut l1016: i64 = 0i64;
    let mut l1017: i64 = 0i64;
    let mut l1018: i32 = 0i32;
    let mut l1019: i64 = 0i64;
    let mut l1020: i64 = 0i64;
    let mut l1021: i32 = 0i32;
    let mut l1022: i64 = 0i64;
    let mut l1023: i64 = 0i64;
    let mut l1024: i32 = 0i32;
    let mut l1025: i64 = 0i64;
    let mut l1026: i64 = 0i64;
    let mut l1027: i32 = 0i32;
    let mut l1028: i64 = 0i64;
    let mut l1029: i64 = 0i64;
    let mut l1030: i32 = 0i32;
    let mut l1031: i64 = 0i64;
    let mut l1032: i64 = 0i64;
    let mut l1033: i32 = 0i32;
    let mut l1034: i64 = 0i64;
    let mut l1035: i64 = 0i64;
    let mut l1036: i32 = 0i32;
    let mut l1037: i64 = 0i64;
    let mut l1038: i64 = 0i64;
    let mut l1039: i32 = 0i32;
    let mut l1040: i64 = 0i64;
    let mut l1041: i64 = 0i64;
    let mut l1042: i32 = 0i32;
    let mut l1043: i64 = 0i64;
    let mut l1044: i64 = 0i64;
    let mut l1045: i32 = 0i32;
    let mut l1046: i64 = 0i64;
    let mut l1047: i64 = 0i64;
    let mut l1048: i32 = 0i32;
    let mut l1049: i64 = 0i64;
    let mut l1050: i64 = 0i64;
    let mut l1051: i32 = 0i32;
    let mut l1052: i64 = 0i64;
    let mut l1053: i64 = 0i64;
    let mut l1054: i32 = 0i32;
    let mut l1055: i64 = 0i64;
    let mut l1056: i64 = 0i64;
    let mut l1057: i32 = 0i32;
    let mut l1058: i64 = 0i64;
    let mut l1059: i64 = 0i64;
    let mut l1060: i32 = 0i32;
    let mut l1061: i64 = 0i64;
    let mut l1062: i64 = 0i64;
    let mut l1063: i32 = 0i32;
    let mut l1064: i64 = 0i64;
    let mut l1065: i64 = 0i64;
    let mut l1066: i32 = 0i32;
    let mut l1067: i64 = 0i64;
    let mut l1068: i64 = 0i64;
    let mut l1069: i32 = 0i32;
    let mut l1070: i64 = 0i64;
    let mut l1071: i64 = 0i64;
    let mut l1072: i32 = 0i32;
    let mut l1073: i64 = 0i64;
    let mut l1074: i64 = 0i64;
    let mut l1075: i32 = 0i32;
    let mut l1076: i64 = 0i64;
    let mut l1077: i64 = 0i64;
    let mut l1078: i32 = 0i32;
    let mut l1079: i64 = 0i64;
    let mut l1080: i64 = 0i64;
    let mut l1081: i32 = 0i32;
    let mut l1082: i64 = 0i64;
    let mut l1083: i64 = 0i64;
    let mut l1084: i32 = 0i32;
    let mut l1085: i64 = 0i64;
    let mut l1086: i64 = 0i64;
    let mut l1087: i32 = 0i32;
    let mut l1088: i64 = 0i64;
    let mut l1089: i64 = 0i64;
    let mut l1090: i32 = 0i32;
    let mut l1091: i64 = 0i64;
    let mut l1092: i64 = 0i64;
    let mut l1093: i32 = 0i32;
    let mut l1094: i64 = 0i64;
    let mut l1095: i64 = 0i64;
    let mut l1096: i32 = 0i32;
    let mut l1097: i64 = 0i64;
    let mut l1098: i64 = 0i64;
    let mut l1099: i32 = 0i32;
    let mut l1100: i64 = 0i64;
    let mut l1101: i64 = 0i64;
    let mut l1102: i32 = 0i32;
    let mut l1103: i64 = 0i64;
    let mut l1104: i64 = 0i64;
    let mut l1105: i32 = 0i32;
    let mut l1106: i64 = 0i64;
    let mut l1107: i64 = 0i64;
    let mut l1108: i32 = 0i32;
    let mut l1109: i64 = 0i64;
    let mut l1110: i64 = 0i64;
    let mut l1111: i32 = 0i32;
    let mut l1112: i64 = 0i64;
    let mut l1113: i64 = 0i64;
    let mut l1114: i32 = 0i32;
    let mut l1115: i64 = 0i64;
    let mut l1116: i64 = 0i64;
    let mut l1117: i32 = 0i32;
    let mut l1118: i64 = 0i64;
    let mut l1119: i64 = 0i64;
    let mut l1120: i32 = 0i32;
    let mut l1121: i64 = 0i64;
    let mut l1122: i64 = 0i64;
    let mut l1123: i32 = 0i32;
    let mut l1124: i64 = 0i64;
    let mut l1125: i64 = 0i64;
    let mut l1126: i32 = 0i32;
    let mut l1127: i64 = 0i64;
    let mut l1128: i64 = 0i64;
    let mut l1129: i32 = 0i32;
    let mut l1130: i64 = 0i64;
    let mut l1131: i64 = 0i64;
    let mut l1132: i32 = 0i32;
    let mut l1133: i64 = 0i64;
    let mut l1134: i64 = 0i64;
    let mut l1135: i32 = 0i32;
    let mut l1136: i64 = 0i64;
    let mut l1137: i64 = 0i64;
    let mut l1138: i32 = 0i32;
    let mut l1139: i64 = 0i64;
    let mut l1140: i64 = 0i64;
    let mut l1141: i32 = 0i32;
    let mut l1142: i64 = 0i64;
    let mut l1143: i64 = 0i64;
    let mut l1144: i32 = 0i32;
    let mut l1145: i64 = 0i64;
    let mut l1146: i64 = 0i64;
    let mut l1147: i32 = 0i32;
    let mut l1148: i64 = 0i64;
    let mut l1149: i64 = 0i64;
    let mut l1150: i32 = 0i32;
    let mut l1151: i64 = 0i64;
    let mut l1152: i64 = 0i64;
    let mut l1153: i32 = 0i32;
    let mut l1154: i64 = 0i64;
    let mut l1155: i64 = 0i64;
    let mut l1156: i32 = 0i32;
    let mut l1157: i64 = 0i64;
    let mut l1158: i64 = 0i64;
    let mut l1159: i32 = 0i32;
    let mut l1160: i64 = 0i64;
    let mut l1161: i64 = 0i64;
    let mut l1162: i32 = 0i32;
    let mut l1163: i64 = 0i64;
    let mut l1164: i64 = 0i64;
    let mut l1165: i32 = 0i32;
    let mut l1166: i64 = 0i64;
    let mut l1167: i64 = 0i64;
    let mut l1168: i32 = 0i32;
    let mut l1169: i64 = 0i64;
    let mut l1170: i64 = 0i64;
    let mut l1171: i32 = 0i32;
    let mut l1172: i64 = 0i64;
    let mut l1173: i64 = 0i64;
    let mut l1174: i32 = 0i32;
    let mut l1175: i64 = 0i64;
    let mut l1176: i64 = 0i64;
    let mut l1177: i32 = 0i32;
    let mut l1178: i64 = 0i64;
    let mut l1179: i64 = 0i64;
    let mut l1180: i32 = 0i32;
    let mut l1181: i64 = 0i64;
    let mut l1182: i64 = 0i64;
    let mut l1183: i32 = 0i32;
    let mut l1184: i64 = 0i64;
    let mut l1185: i64 = 0i64;
    let mut l1186: i32 = 0i32;
    let mut l1187: i64 = 0i64;
    let mut l1188: i64 = 0i64;
    let mut l1189: i32 = 0i32;
    let mut l1190: i64 = 0i64;
    let mut l1191: i64 = 0i64;
    let mut l1192: i32 = 0i32;
    let mut l1193: i64 = 0i64;
    let mut l1194: i64 = 0i64;
    let mut l1195: i32 = 0i32;
    let mut l1196: i64 = 0i64;
    let mut l1197: i64 = 0i64;
    let mut l1198: i32 = 0i32;
    let mut l1199: i64 = 0i64;
    let mut l1200: i64 = 0i64;
    let mut l1201: i32 = 0i32;
    let mut l1202: i64 = 0i64;
    let mut l1203: i64 = 0i64;
    let mut l1204: i32 = 0i32;
    let mut l1205: i64 = 0i64;
    let mut l1206: i64 = 0i64;
    let mut l1207: i32 = 0i32;
    let mut l1208: i64 = 0i64;
    let mut l1209: i64 = 0i64;
    let mut l1210: i32 = 0i32;
    let mut l1211: i64 = 0i64;
    let mut l1212: i64 = 0i64;
    let mut l1213: i32 = 0i32;
    let mut l1214: i64 = 0i64;
    let mut l1215: i64 = 0i64;
    let mut l1216: i32 = 0i32;
    let mut l1217: i64 = 0i64;
    let mut l1218: i64 = 0i64;
    let mut l1219: i32 = 0i32;
    let mut l1220: i64 = 0i64;
    let mut l1221: i64 = 0i64;
    let mut l1222: i32 = 0i32;
    let mut l1223: i64 = 0i64;
    let mut l1224: i64 = 0i64;
    let mut l1225: i32 = 0i32;
    let mut l1226: i64 = 0i64;
    let mut l1227: i64 = 0i64;
    let mut l1228: i32 = 0i32;
    let mut l1229: i64 = 0i64;
    let mut l1230: i64 = 0i64;
    let mut l1231: i32 = 0i32;
    let mut l1232: i64 = 0i64;
    let mut l1233: i64 = 0i64;
    let mut l1234: i32 = 0i32;
    let mut l1235: i64 = 0i64;
    let mut l1236: i64 = 0i64;
    let mut l1237: i32 = 0i32;
    let mut l1238: i64 = 0i64;
    let mut l1239: i64 = 0i64;
    let mut l1240: i32 = 0i32;
    let mut l1241: i64 = 0i64;
    let mut l1242: i64 = 0i64;
    let mut l1243: i32 = 0i32;
    let mut l1244: i64 = 0i64;
    let mut l1245: i64 = 0i64;
    let mut l1246: i32 = 0i32;
    let mut l1247: i64 = 0i64;
    let mut l1248: i64 = 0i64;
    let mut l1249: i32 = 0i32;
    let mut l1250: i64 = 0i64;
    let mut l1251: i64 = 0i64;
    let mut l1252: i32 = 0i32;
    let mut l1253: i64 = 0i64;
    let mut l1254: i64 = 0i64;
    let mut l1255: i32 = 0i32;
    let mut l1256: i64 = 0i64;
    let mut l1257: i64 = 0i64;
    let mut l1258: i32 = 0i32;
    let mut l1259: i64 = 0i64;
    let mut l1260: i64 = 0i64;
    let mut l1261: i32 = 0i32;
    let mut l1262: i64 = 0i64;
    let mut l1263: i64 = 0i64;
    let mut l1264: i32 = 0i32;
    let mut l1265: i64 = 0i64;
    let mut l1266: i64 = 0i64;
    let mut l1267: i32 = 0i32;
    let mut l1268: i64 = 0i64;
    let mut l1269: i64 = 0i64;
    let mut l1270: i32 = 0i32;
    let mut l1271: i64 = 0i64;
    let mut l1272: i64 = 0i64;
    let mut l1273: i32 = 0i32;
    let mut l1274: i64 = 0i64;
    let mut l1275: i64 = 0i64;
    let mut l1276: i32 = 0i32;
    let mut l1277: i64 = 0i64;
    let mut l1278: i64 = 0i64;
    let mut l1279: i32 = 0i32;
    let mut l1280: i64 = 0i64;
    let mut l1281: i64 = 0i64;
    let mut l1282: i32 = 0i32;
    let mut l1283: i64 = 0i64;
    let mut l1284: i64 = 0i64;
    let mut l1285: i32 = 0i32;
    let mut l1286: i64 = 0i64;
    let mut l1287: i64 = 0i64;
    let mut l1288: i32 = 0i32;
    let mut l1289: i64 = 0i64;
    let mut l1290: i64 = 0i64;
    let mut l1291: i32 = 0i32;
    let mut l1292: i64 = 0i64;
    let mut l1293: i64 = 0i64;
    let mut l1294: i32 = 0i32;
    let mut l1295: i64 = 0i64;
    let mut l1296: i64 = 0i64;
    let mut l1297: i32 = 0i32;
    let mut l1298: i64 = 0i64;
    let mut l1299: i64 = 0i64;
    let mut l1300: i32 = 0i32;
    let mut l1301: i64 = 0i64;
    let mut l1302: i64 = 0i64;
    let mut l1303: i32 = 0i32;
    let mut l1304: i64 = 0i64;
    let mut l1305: i64 = 0i64;
    let mut l1306: i32 = 0i32;
    let mut l1307: i64 = 0i64;
    let mut l1308: i64 = 0i64;
    let mut l1309: i32 = 0i32;
    let mut l1310: i64 = 0i64;
    let mut l1311: i64 = 0i64;
    let mut l1312: i32 = 0i32;
    let mut l1313: i64 = 0i64;
    let mut l1314: i64 = 0i64;
    let mut l1315: i32 = 0i32;
    let mut l1316: i64 = 0i64;
    let mut l1317: i64 = 0i64;
    let mut l1318: i32 = 0i32;
    let mut l1319: i64 = 0i64;
    let mut l1320: i64 = 0i64;
    let mut l1321: i32 = 0i32;
    let mut l1322: i64 = 0i64;
    let mut l1323: i64 = 0i64;
    let mut l1324: i32 = 0i32;
    let mut l1325: i64 = 0i64;
    let mut l1326: i64 = 0i64;
    let mut l1327: i32 = 0i32;
    let mut l1328: i64 = 0i64;
    let mut l1329: i64 = 0i64;
    let mut l1330: i32 = 0i32;
    let mut l1331: i64 = 0i64;
    let mut l1332: i64 = 0i64;
    let mut l1333: i32 = 0i32;
    let mut l1334: i64 = 0i64;
    let mut l1335: i64 = 0i64;
    let mut l1336: i32 = 0i32;
    let mut l1337: i64 = 0i64;
    let mut l1338: i64 = 0i64;
    let mut l1339: i32 = 0i32;
    let mut l1340: i64 = 0i64;
    let mut l1341: i64 = 0i64;
    let mut l1342: i32 = 0i32;
    let mut l1343: i64 = 0i64;
    let mut l1344: i64 = 0i64;
    let mut l1345: i32 = 0i32;
    let mut l1346: i64 = 0i64;
    let mut l1347: i64 = 0i64;
    let mut l1348: i32 = 0i32;
    let mut l1349: i64 = 0i64;
    let mut l1350: i64 = 0i64;
    let mut l1351: i32 = 0i32;
    let mut l1352: i64 = 0i64;
    let mut l1353: i64 = 0i64;
    let mut l1354: i32 = 0i32;
    let mut l1355: i64 = 0i64;
    let mut l1356: i64 = 0i64;
    let mut l1357: i32 = 0i32;
    let mut l1358: i64 = 0i64;
    let mut l1359: i64 = 0i64;
    let mut l1360: i32 = 0i32;
    let mut l1361: i64 = 0i64;
    let mut l1362: i64 = 0i64;
    let mut l1363: i32 = 0i32;
    let mut l1364: i64 = 0i64;
    let mut l1365: i64 = 0i64;
    let mut l1366: i32 = 0i32;
    let mut l1367: i64 = 0i64;
    let mut l1368: i64 = 0i64;
    let mut l1369: i32 = 0i32;
    let mut l1370: i64 = 0i64;
    let mut l1371: i64 = 0i64;
    let mut l1372: i32 = 0i32;
    let mut l1373: i64 = 0i64;
    let mut l1374: i64 = 0i64;
    let mut l1375: i32 = 0i32;
    let mut l1376: i64 = 0i64;
    let mut l1377: i64 = 0i64;
    let mut l1378: i32 = 0i32;
    let mut l1379: i64 = 0i64;
    let mut l1380: i64 = 0i64;
    let mut l1381: i32 = 0i32;
    let mut l1382: i64 = 0i64;
    let mut l1383: i64 = 0i64;
    let mut l1384: i32 = 0i32;
    let mut l1385: i64 = 0i64;
    let mut l1386: i64 = 0i64;
    let mut l1387: i32 = 0i32;
    let mut l1388: i64 = 0i64;
    let mut l1389: i64 = 0i64;
    let mut l1390: i32 = 0i32;
    let mut l1391: i64 = 0i64;
    let mut l1392: i64 = 0i64;
    let mut l1393: i32 = 0i32;
    let mut l1394: i64 = 0i64;
    let mut l1395: i64 = 0i64;
    let mut l1396: i32 = 0i32;
    let mut l1397: i64 = 0i64;
    let mut l1398: i64 = 0i64;
    let mut l1399: i32 = 0i32;
    let mut l1400: i64 = 0i64;
    let mut l1401: i64 = 0i64;
    let mut l1402: i32 = 0i32;
    let mut l1403: i64 = 0i64;
    let mut l1404: i64 = 0i64;
    let mut l1405: i32 = 0i32;
    let mut l1406: i64 = 0i64;
    let mut l1407: i64 = 0i64;
    let mut l1408: i32 = 0i32;
    let mut l1409: i64 = 0i64;
    let mut l1410: i64 = 0i64;
    let mut l1411: i32 = 0i32;
    let mut l1412: i64 = 0i64;
    let mut l1413: i64 = 0i64;
    let mut l1414: i32 = 0i32;
    let mut l1415: i64 = 0i64;
    let mut l1416: i64 = 0i64;
    let mut l1417: i32 = 0i32;
    let mut l1418: i64 = 0i64;
    let mut l1419: i64 = 0i64;
    let mut l1420: i32 = 0i32;
    let mut l1421: i64 = 0i64;
    let mut l1422: i64 = 0i64;
    let mut l1423: i32 = 0i32;
    let mut l1424: i64 = 0i64;
    let mut l1425: i64 = 0i64;
    let mut l1426: i32 = 0i32;
    let mut l1427: i64 = 0i64;
    let mut l1428: i64 = 0i64;
    let mut l1429: i32 = 0i32;
    let mut l1430: i64 = 0i64;
    let mut l1431: i64 = 0i64;
    let mut l1432: i32 = 0i32;
    let mut l1433: i64 = 0i64;
    let mut l1434: i64 = 0i64;
    let mut l1435: i32 = 0i32;
    let mut l1436: i64 = 0i64;
    let mut l1437: i64 = 0i64;
    let mut l1438: i32 = 0i32;
    let mut l1439: i64 = 0i64;
    let mut l1440: i64 = 0i64;
    let mut l1441: i32 = 0i32;
    let mut l1442: i64 = 0i64;
    let mut l1443: i64 = 0i64;
    let mut l1444: i32 = 0i32;
    let mut l1445: i64 = 0i64;
    let mut l1446: i64 = 0i64;
    let mut l1447: i32 = 0i32;
    let mut l1448: i64 = 0i64;
    let mut l1449: i64 = 0i64;
    let mut l1450: i32 = 0i32;
    let mut l1451: i64 = 0i64;
    let mut l1452: i64 = 0i64;
    let mut l1453: i32 = 0i32;
    let mut l1454: i64 = 0i64;
    let mut l1455: i64 = 0i64;
    let mut l1456: i32 = 0i32;
    let mut l1457: i64 = 0i64;
    let mut l1458: i64 = 0i64;
    let mut l1459: i32 = 0i32;
    let mut l1460: i64 = 0i64;
    let mut l1461: i64 = 0i64;
    let mut l1462: i32 = 0i32;
    let mut l1463: i64 = 0i64;
    let mut l1464: i64 = 0i64;
    let mut l1465: i32 = 0i32;
    let mut l1466: i64 = 0i64;
    let mut l1467: i64 = 0i64;
    let mut l1468: i32 = 0i32;
    let mut l1469: i64 = 0i64;
    let mut l1470: i64 = 0i64;
    let mut l1471: i32 = 0i32;
    let mut l1472: i64 = 0i64;
    let mut l1473: i64 = 0i64;
    let mut l1474: i32 = 0i32;
    let mut l1475: i64 = 0i64;
    let mut l1476: i64 = 0i64;
    let mut l1477: i32 = 0i32;
    let mut l1478: i64 = 0i64;
    let mut l1479: i64 = 0i64;
    let mut l1480: i32 = 0i32;
    let mut l1481: i64 = 0i64;
    let mut l1482: i64 = 0i64;
    let mut l1483: i32 = 0i32;
    let mut l1484: i64 = 0i64;
    let mut l1485: i64 = 0i64;
    let mut l1486: i32 = 0i32;
    let mut l1487: i64 = 0i64;
    let mut l1488: i64 = 0i64;
    let mut l1489: i32 = 0i32;
    let mut l1490: i64 = 0i64;
    let mut l1491: i64 = 0i64;
    let mut l1492: i32 = 0i32;
    let mut l1493: i64 = 0i64;
    let mut l1494: i64 = 0i64;
    let mut l1495: i32 = 0i32;
    let mut l1496: i64 = 0i64;
    let mut l1497: i64 = 0i64;
    let mut l1498: i32 = 0i32;
    let mut l1499: i64 = 0i64;
    let mut l1500: i64 = 0i64;
    let mut l1501: i32 = 0i32;
    let mut l1502: i64 = 0i64;
    let mut l1503: i64 = 0i64;
    let mut l1504: i32 = 0i32;
    let mut l1505: i64 = 0i64;
    let mut l1506: i64 = 0i64;
    let mut l1507: i32 = 0i32;
    let mut l1508: i64 = 0i64;
    let mut l1509: i64 = 0i64;
    let mut l1510: i32 = 0i32;
    let mut l1511: i64 = 0i64;
    let mut l1512: i64 = 0i64;
    let mut l1513: i32 = 0i32;
    let mut l1514: i64 = 0i64;
    let mut l1515: i64 = 0i64;
    let mut l1516: i32 = 0i32;
    let mut l1517: i64 = 0i64;
    let mut l1518: i64 = 0i64;
    let mut l1519: i32 = 0i32;
    let mut l1520: i64 = 0i64;
    let mut l1521: i64 = 0i64;
    let mut l1522: i32 = 0i32;
    let mut l1523: i64 = 0i64;
    let mut l1524: i64 = 0i64;
    let mut l1525: i32 = 0i32;
    let mut l1526: i64 = 0i64;
    let mut l1527: i64 = 0i64;
    let mut l1528: i32 = 0i32;
    let mut l1529: i64 = 0i64;
    let mut l1530: i64 = 0i64;
    let mut l1531: i32 = 0i32;
    let mut l1532: i64 = 0i64;
    let mut l1533: i64 = 0i64;
    let mut l1534: i32 = 0i32;
    let mut l1535: i64 = 0i64;
    let mut l1536: i64 = 0i64;
    let mut l1537: i32 = 0i32;
    let mut l1538: i64 = 0i64;
    let mut l1539: i64 = 0i64;
    let mut l1540: i32 = 0i32;
    let mut l1541: i64 = 0i64;
    let mut l1542: i64 = 0i64;
    let mut l1543: i32 = 0i32;
    let mut l1544: i64 = 0i64;
    let mut l1545: i64 = 0i64;
    let mut l1546: i32 = 0i32;
    let mut l1547: i64 = 0i64;
    let mut l1548: i64 = 0i64;
    let mut l1549: i32 = 0i32;
    let mut l1550: i64 = 0i64;
    let mut l1551: i64 = 0i64;
    let mut l1552: i32 = 0i32;
    let mut l1553: i64 = 0i64;
    let mut l1554: i64 = 0i64;
    let mut l1555: i32 = 0i32;
    let mut l1556: i64 = 0i64;
    let mut l1557: i64 = 0i64;
    let mut l1558: i32 = 0i32;
    let mut l1559: i64 = 0i64;
    let mut l1560: i64 = 0i64;
    let mut l1561: i32 = 0i32;
    let mut l1562: i64 = 0i64;
    let mut l1563: i64 = 0i64;
    let mut l1564: i32 = 0i32;
    let mut l1565: i64 = 0i64;
    let mut l1566: i64 = 0i64;
    let mut l1567: i32 = 0i32;
    let mut l1568: i64 = 0i64;
    let mut l1569: i64 = 0i64;
    let mut l1570: i32 = 0i32;
    let mut l1571: i64 = 0i64;
    let mut l1572: i64 = 0i64;
    let mut l1573: i32 = 0i32;
    let mut l1574: i64 = 0i64;
    let mut l1575: i64 = 0i64;
    let mut l1576: i32 = 0i32;
    let mut l1577: i64 = 0i64;
    let mut l1578: i64 = 0i64;
    let mut l1579: i32 = 0i32;
    let mut l1580: i64 = 0i64;
    let mut l1581: i64 = 0i64;
    let mut l1582: i32 = 0i32;
    let mut l1583: i64 = 0i64;
    let mut l1584: i64 = 0i64;
    let mut l1585: i32 = 0i32;
    let mut l1586: i64 = 0i64;
    let mut l1587: i64 = 0i64;
    let mut l1588: i32 = 0i32;
    let mut l1589: i64 = 0i64;
    let mut l1590: i64 = 0i64;
    let mut l1591: i32 = 0i32;
    let mut l1592: i64 = 0i64;
    let mut l1593: i64 = 0i64;
    let mut l1594: i32 = 0i32;
    let mut l1595: i64 = 0i64;
    let mut l1596: i64 = 0i64;
    let mut l1597: i32 = 0i32;
    let mut l1598: i64 = 0i64;
    let mut l1599: i64 = 0i64;
    let mut l1600: i32 = 0i32;
    let mut l1601: i64 = 0i64;
    let mut l1602: i64 = 0i64;
    let mut l1603: i32 = 0i32;
    let mut l1604: i64 = 0i64;
    let mut l1605: i64 = 0i64;
    let mut l1606: i32 = 0i32;
    let mut l1607: i64 = 0i64;
    let mut l1608: i64 = 0i64;
    let mut l1609: i32 = 0i32;
    let mut l1610: i64 = 0i64;
    let mut l1611: i64 = 0i64;
    let mut l1612: i32 = 0i32;
    let mut l1613: i64 = 0i64;
    let mut l1614: i64 = 0i64;
    let mut l1615: i32 = 0i32;
    let mut l1616: i64 = 0i64;
    let mut l1617: i64 = 0i64;
    let mut l1618: i32 = 0i32;
    let mut l1619: i64 = 0i64;
    let mut l1620: i64 = 0i64;
    let mut l1621: i32 = 0i32;
    let mut l1622: i64 = 0i64;
    let mut l1623: i64 = 0i64;
    let mut l1624: i32 = 0i32;
    let mut l1625: i64 = 0i64;
    let mut l1626: i64 = 0i64;
    let mut l1627: i32 = 0i32;
    let mut l1628: i64 = 0i64;
    let mut l1629: i64 = 0i64;
    let mut l1630: i32 = 0i32;
    let mut l1631: i64 = 0i64;
    let mut l1632: i64 = 0i64;
    let mut l1633: i32 = 0i32;
    let mut l1634: i64 = 0i64;
    let mut l1635: i64 = 0i64;
    let mut l1636: i32 = 0i32;
    let mut l1637: i64 = 0i64;
    let mut l1638: i64 = 0i64;
    let mut l1639: i32 = 0i32;
    let mut l1640: i64 = 0i64;
    let mut l1641: i64 = 0i64;
    let mut l1642: i32 = 0i32;
    let mut l1643: i64 = 0i64;
    let mut l1644: i64 = 0i64;
    let mut l1645: i32 = 0i32;
    let mut l1646: i64 = 0i64;
    let mut l1647: i64 = 0i64;
    let mut l1648: i32 = 0i32;
    let mut l1649: i64 = 0i64;
    let mut l1650: i64 = 0i64;
    let mut l1651: i32 = 0i32;
    let mut l1652: i64 = 0i64;
    let mut l1653: i64 = 0i64;
    let mut l1654: i32 = 0i32;
    let mut l1655: i64 = 0i64;
    let mut l1656: i64 = 0i64;
    let mut l1657: i32 = 0i32;
    let mut l1658: i64 = 0i64;
    let mut l1659: i64 = 0i64;
    let mut l1660: i32 = 0i32;
    let mut l1661: i64 = 0i64;
    let mut l1662: i64 = 0i64;
    let mut l1663: i32 = 0i32;
    let mut l1664: i64 = 0i64;
    let mut l1665: i64 = 0i64;
    let mut l1666: i32 = 0i32;
    let mut l1667: i64 = 0i64;
    let mut l1668: i64 = 0i64;
    let mut l1669: i32 = 0i32;
    let mut l1670: i64 = 0i64;
    let mut l1671: i64 = 0i64;
    let mut l1672: i32 = 0i32;
    let mut l1673: i64 = 0i64;
    let mut l1674: i64 = 0i64;
    let mut l1675: i32 = 0i32;
    let mut l1676: i64 = 0i64;
    let mut l1677: i64 = 0i64;
    let mut l1678: i32 = 0i32;
    let mut l1679: i64 = 0i64;
    let mut l1680: i64 = 0i64;
    let mut l1681: i32 = 0i32;
    let mut l1682: i64 = 0i64;
    let mut l1683: i64 = 0i64;
    let mut l1684: i32 = 0i32;
    let mut l1685: i64 = 0i64;
    let mut l1686: i64 = 0i64;
    let mut l1687: i32 = 0i32;
    let mut l1688: i64 = 0i64;
    let mut l1689: i64 = 0i64;
    let mut l1690: i32 = 0i32;
    let mut l1691: i64 = 0i64;
    let mut l1692: i64 = 0i64;
    let mut l1693: i32 = 0i32;
    let mut l1694: i64 = 0i64;
    let mut l1695: i64 = 0i64;
    let mut l1696: i32 = 0i32;
    let mut l1697: i64 = 0i64;
    let mut l1698: i64 = 0i64;
    let mut l1699: i32 = 0i32;
    let mut l1700: i64 = 0i64;
    let mut l1701: i64 = 0i64;
    let mut l1702: i32 = 0i32;
    let mut l1703: i64 = 0i64;
    let mut l1704: i64 = 0i64;
    let mut l1705: i32 = 0i32;
    let mut l1706: i64 = 0i64;
    let mut l1707: i64 = 0i64;
    let mut l1708: i32 = 0i32;
    let mut l1709: i64 = 0i64;
    let mut l1710: i64 = 0i64;
    let mut l1711: i32 = 0i32;
    let mut l1712: i64 = 0i64;
    let mut l1713: i64 = 0i64;
    let mut l1714: i32 = 0i32;
    let mut l1715: i64 = 0i64;
    let mut l1716: i64 = 0i64;
    let mut l1717: i32 = 0i32;
    let mut l1718: i64 = 0i64;
    let mut l1719: i64 = 0i64;
    let mut l1720: i32 = 0i32;
    let mut l1721: i64 = 0i64;
    let mut l1722: i64 = 0i64;
    let mut l1723: i32 = 0i32;
    let mut l1724: i64 = 0i64;
    let mut l1725: i64 = 0i64;
    let mut l1726: i32 = 0i32;
    let mut l1727: i64 = 0i64;
    let mut l1728: i64 = 0i64;
    let mut l1729: i32 = 0i32;
    let mut l1730: i64 = 0i64;
    let mut l1731: i64 = 0i64;
    let mut l1732: i32 = 0i32;
    let mut l1733: i64 = 0i64;
    let mut l1734: i64 = 0i64;
    let mut l1735: i32 = 0i32;
    let mut l1736: i64 = 0i64;
    let mut l1737: i64 = 0i64;
    let mut l1738: i32 = 0i32;
    let mut l1739: i64 = 0i64;
    let mut l1740: i64 = 0i64;
    let mut l1741: i32 = 0i32;
    let mut l1742: i64 = 0i64;
    let mut l1743: i64 = 0i64;
    let mut l1744: i32 = 0i32;
    let mut l1745: i64 = 0i64;
    let mut l1746: i64 = 0i64;
    let mut l1747: i32 = 0i32;
    let mut l1748: i64 = 0i64;
    let mut l1749: i64 = 0i64;
    let mut l1750: i32 = 0i32;
    let mut l1751: i64 = 0i64;
    let mut l1752: i64 = 0i64;
    let mut l1753: i32 = 0i32;
    let mut l1754: i64 = 0i64;
    let mut l1755: i64 = 0i64;
    let mut l1756: i32 = 0i32;
    let mut l1757: i64 = 0i64;
    let mut l1758: i64 = 0i64;
    let mut l1759: i32 = 0i32;
    let mut l1760: i64 = 0i64;
    let mut l1761: i64 = 0i64;
    let mut l1762: i32 = 0i32;
    let mut l1763: i64 = 0i64;
    let mut l1764: i64 = 0i64;
    let mut l1765: i32 = 0i32;
    let mut l1766: i64 = 0i64;
    let mut l1767: i64 = 0i64;
    let mut l1768: i32 = 0i32;
    let mut l1769: i64 = 0i64;
    let mut l1770: i64 = 0i64;
    let mut l1771: i32 = 0i32;
    let mut l1772: i64 = 0i64;
    let mut l1773: i64 = 0i64;
    let mut l1774: i32 = 0i32;
    let mut l1775: i64 = 0i64;
    let mut l1776: i64 = 0i64;
    let mut l1777: i32 = 0i32;
    let mut l1778: i64 = 0i64;
    let mut l1779: i64 = 0i64;
    let mut l1780: i32 = 0i32;
    let mut l1781: i64 = 0i64;
    let mut l1782: i64 = 0i64;
    let mut l1783: i32 = 0i32;
    let mut l1784: i64 = 0i64;
    let mut l1785: i64 = 0i64;
    let mut l1786: i32 = 0i32;
    let mut l1787: i64 = 0i64;
    let mut l1788: i64 = 0i64;
    let mut l1789: i32 = 0i32;
    let mut l1790: i64 = 0i64;
    let mut l1791: i64 = 0i64;
    let mut l1792: i32 = 0i32;
    let mut l1793: i64 = 0i64;
    let mut l1794: i64 = 0i64;
    let mut l1795: i32 = 0i32;
    let mut l1796: i64 = 0i64;
    let mut l1797: i64 = 0i64;
    let mut l1798: i32 = 0i32;
    let mut l1799: i64 = 0i64;
    let mut l1800: i64 = 0i64;
    let mut l1801: i32 = 0i32;
    let mut l1802: i64 = 0i64;
    let mut l1803: i64 = 0i64;
    let mut l1804: i32 = 0i32;
    let mut l1805: i64 = 0i64;
    let mut l1806: i64 = 0i64;
    let mut l1807: i32 = 0i32;
    let mut l1808: i64 = 0i64;
    let mut l1809: i64 = 0i64;
    let mut l1810: i32 = 0i32;
    let mut l1811: i64 = 0i64;
    let mut l1812: i64 = 0i64;
    let mut l1813: i32 = 0i32;
    let mut l1814: i64 = 0i64;
    let mut l1815: i64 = 0i64;
    let mut l1816: i32 = 0i32;
    let mut l1817: i64 = 0i64;
    let mut l1818: i64 = 0i64;
    let mut l1819: i32 = 0i32;
    let mut l1820: i64 = 0i64;
    let mut l1821: i64 = 0i64;
    let mut l1822: i32 = 0i32;
    let mut l1823: i64 = 0i64;
    let mut l1824: i64 = 0i64;
    let mut l1825: i32 = 0i32;
    let mut l1826: i64 = 0i64;
    let mut l1827: i64 = 0i64;
    let mut l1828: i32 = 0i32;
    let mut l1829: i64 = 0i64;
    let mut l1830: i64 = 0i64;
    let mut l1831: i32 = 0i32;
    let mut l1832: i64 = 0i64;
    let mut l1833: i64 = 0i64;
    let mut l1834: i32 = 0i32;
    let mut l1835: i64 = 0i64;
    let mut l1836: i64 = 0i64;
    let mut l1837: i32 = 0i32;
    let mut l1838: i64 = 0i64;
    let mut l1839: i64 = 0i64;
    let mut l1840: i32 = 0i32;
    let mut l1841: i64 = 0i64;
    let mut l1842: i64 = 0i64;
    let mut l1843: i32 = 0i32;
    let mut l1844: i64 = 0i64;
    let mut l1845: i64 = 0i64;
    let mut l1846: i32 = 0i32;
    let mut l1847: i64 = 0i64;
    let mut l1848: i64 = 0i64;
    let mut l1849: i32 = 0i32;
    let mut l1850: i64 = 0i64;
    let mut l1851: i64 = 0i64;
    let mut l1852: i32 = 0i32;
    let mut l1853: i64 = 0i64;
    let mut l1854: i64 = 0i64;
    let mut l1855: i32 = 0i32;
    let mut l1856: i64 = 0i64;
    let mut l1857: i64 = 0i64;
    let mut l1858: i32 = 0i32;
    let mut l1859: i64 = 0i64;
    let mut l1860: i64 = 0i64;
    let mut l1861: i32 = 0i32;
    let mut l1862: i64 = 0i64;
    let mut l1863: i64 = 0i64;
    let mut l1864: i32 = 0i32;
    let mut l1865: i64 = 0i64;
    let mut l1866: i64 = 0i64;
    let mut l1867: i32 = 0i32;
    let mut l1868: i64 = 0i64;
    let mut l1869: i64 = 0i64;
    let mut l1870: i32 = 0i32;
    let mut l1871: i64 = 0i64;
    let mut l1872: i64 = 0i64;
    let mut l1873: i32 = 0i32;
    let mut l1874: i64 = 0i64;
    let mut l1875: i64 = 0i64;
    let mut l1876: i32 = 0i32;
    let mut l1877: i64 = 0i64;
    let mut l1878: i64 = 0i64;
    let mut l1879: i32 = 0i32;
    let mut l1880: i64 = 0i64;
    let mut l1881: i64 = 0i64;
    let mut l1882: i32 = 0i32;
    let mut l1883: i64 = 0i64;
    let mut l1884: i64 = 0i64;
    let mut l1885: i32 = 0i32;
    let mut l1886: i64 = 0i64;
    let mut l1887: i64 = 0i64;
    let mut l1888: i32 = 0i32;
    let mut l1889: i64 = 0i64;
    let mut l1890: i64 = 0i64;
    let mut l1891: i32 = 0i32;
    let mut l1892: i64 = 0i64;
    let mut l1893: i64 = 0i64;
    let mut l1894: i32 = 0i32;
    let mut l1895: i64 = 0i64;
    let mut l1896: i64 = 0i64;
    let mut l1897: i32 = 0i32;
    let mut l1898: i64 = 0i64;
    let mut l1899: i64 = 0i64;
    let mut l1900: i32 = 0i32;
    let mut l1901: i64 = 0i64;
    let mut l1902: i64 = 0i64;
    let mut l1903: i32 = 0i32;
    let mut l1904: i64 = 0i64;
    let mut l1905: i64 = 0i64;
    let mut l1906: i32 = 0i32;
    let mut l1907: i64 = 0i64;
    let mut l1908: i64 = 0i64;
    let mut l1909: i32 = 0i32;
    let mut l1910: i64 = 0i64;
    let mut l1911: i64 = 0i64;
    let mut l1912: i32 = 0i32;
    let mut l1913: i64 = 0i64;
    let mut l1914: i64 = 0i64;
    let mut l1915: i32 = 0i32;
    let mut l1916: i64 = 0i64;
    let mut l1917: i64 = 0i64;
    let mut l1918: i32 = 0i32;
    let mut l1919: i64 = 0i64;
    let mut l1920: i64 = 0i64;
    let mut l1921: i32 = 0i32;
    let mut l1922: i64 = 0i64;
    let mut l1923: i64 = 0i64;
    let mut l1924: i32 = 0i32;
    let mut l1925: i64 = 0i64;
    let mut l1926: i64 = 0i64;
    let mut l1927: i32 = 0i32;
    let mut l1928: i64 = 0i64;
    let mut l1929: i64 = 0i64;
    let mut l1930: i32 = 0i32;
    let mut l1931: i64 = 0i64;
    let mut l1932: i64 = 0i64;
    let mut l1933: i32 = 0i32;
    let mut l1934: i64 = 0i64;
    let mut l1935: i64 = 0i64;
    let mut l1936: i32 = 0i32;
    let mut l1937: i64 = 0i64;
    let mut l1938: i64 = 0i64;
    let mut l1939: i32 = 0i32;
    let mut l1940: i64 = 0i64;
    let mut l1941: i64 = 0i64;
    let mut l1942: i32 = 0i32;
    let mut l1943: i64 = 0i64;
    let mut l1944: i64 = 0i64;
    let mut l1945: i32 = 0i32;
    let mut l1946: i64 = 0i64;
    let mut l1947: i64 = 0i64;
    let mut l1948: i32 = 0i32;
    let mut l1949: i64 = 0i64;
    let mut l1950: i64 = 0i64;
    let mut l1951: i32 = 0i32;
    let mut l1952: i64 = 0i64;
    let mut l1953: i64 = 0i64;
    let mut l1954: i32 = 0i32;
    let mut l1955: i64 = 0i64;
    let mut l1956: i64 = 0i64;
    let mut l1957: i32 = 0i32;
    let mut l1958: i64 = 0i64;
    let mut l1959: i64 = 0i64;
    let mut l1960: i32 = 0i32;
    let mut l1961: i64 = 0i64;
    let mut l1962: i64 = 0i64;
    let mut l1963: i32 = 0i32;
    let mut l1964: i64 = 0i64;
    let mut l1965: i64 = 0i64;
    let mut l1966: i32 = 0i32;
    let mut l1967: i64 = 0i64;
    let mut l1968: i64 = 0i64;
    let mut l1969: i32 = 0i32;
    let mut l1970: i64 = 0i64;
    let mut l1971: i64 = 0i64;
    let mut l1972: i32 = 0i32;
    let mut l1973: i64 = 0i64;
    let mut l1974: i64 = 0i64;
    let mut l1975: i32 = 0i32;
    let mut l1976: i64 = 0i64;
    let mut l1977: i64 = 0i64;
    let mut l1978: i32 = 0i32;
    let mut l1979: i64 = 0i64;
    let mut l1980: i64 = 0i64;
    let mut l1981: i32 = 0i32;
    let mut l1982: i64 = 0i64;
    let mut l1983: i64 = 0i64;
    let mut l1984: i32 = 0i32;
    let mut l1985: i64 = 0i64;
    let mut l1986: i64 = 0i64;
    let mut l1987: i32 = 0i32;
    let mut l1988: i64 = 0i64;
    let mut l1989: i64 = 0i64;
    let mut l1990: i32 = 0i32;
    let mut l1991: i64 = 0i64;
    let mut l1992: i64 = 0i64;
    let mut l1993: i32 = 0i32;
    let mut l1994: i64 = 0i64;
    let mut l1995: i64 = 0i64;
    let mut l1996: i32 = 0i32;
    let mut l1997: i64 = 0i64;
    let mut l1998: i64 = 0i64;
    let mut l1999: i32 = 0i32;
    let mut l2000: i64 = 0i64;
    let mut l2001: i64 = 0i64;
    let mut l2002: i32 = 0i32;
    let mut l2003: i64 = 0i64;
    let mut l2004: i64 = 0i64;
    let mut l2005: i32 = 0i32;
    let mut l2006: i64 = 0i64;
    let mut l2007: i64 = 0i64;
    let mut l2008: i32 = 0i32;
    let mut l2009: i64 = 0i64;
    let mut l2010: i64 = 0i64;
    let mut l2011: i32 = 0i32;
    let mut l2012: i64 = 0i64;
    let mut l2013: i64 = 0i64;
    let mut l2014: i32 = 0i32;
    let mut l2015: i64 = 0i64;
    let mut l2016: i64 = 0i64;
    let mut l2017: i32 = 0i32;
    let mut l2018: i64 = 0i64;
    let mut l2019: i64 = 0i64;
    let mut l2020: i32 = 0i32;
    let mut l2021: i64 = 0i64;
    let mut l2022: i64 = 0i64;
    let mut l2023: i32 = 0i32;
    let mut l2024: i64 = 0i64;
    let mut l2025: i64 = 0i64;
    let mut l2026: i32 = 0i32;
    let mut l2027: i64 = 0i64;
    let mut l2028: i64 = 0i64;
    let mut l2029: i32 = 0i32;
    let mut l2030: i64 = 0i64;
    let mut l2031: i64 = 0i64;
    let mut l2032: i32 = 0i32;
    let mut l2033: i64 = 0i64;
    let mut l2034: i64 = 0i64;
    let mut l2035: i32 = 0i32;
    let mut l2036: i64 = 0i64;
    let mut l2037: i64 = 0i64;
    let mut l2038: i32 = 0i32;
    let mut l2039: i64 = 0i64;
    let mut l2040: i64 = 0i64;
    let mut l2041: i32 = 0i32;
    let mut l2042: i64 = 0i64;
    let mut l2043: i64 = 0i64;
    let mut l2044: i32 = 0i32;
    let mut l2045: i64 = 0i64;
    let mut l2046: i64 = 0i64;
    let mut l2047: i32 = 0i32;
    let mut l2048: i64 = 0i64;
    let mut l2049: i64 = 0i64;
    let mut l2050: i32 = 0i32;
    let mut l2051: i64 = 0i64;
    let mut l2052: i64 = 0i64;
    let mut l2053: i32 = 0i32;
    let mut l2054: i64 = 0i64;
    let mut l2055: i64 = 0i64;
    let mut l2056: i32 = 0i32;
    let mut l2057: i64 = 0i64;
    let mut l2058: i64 = 0i64;
    let mut l2059: i32 = 0i32;
    let mut l2060: i64 = 0i64;
    let mut l2061: i64 = 0i64;
    let mut l2062: i32 = 0i32;
    let mut l2063: i64 = 0i64;
    let mut l2064: i64 = 0i64;
    let mut l2065: i32 = 0i32;
    let mut l2066: i64 = 0i64;
    let mut l2067: i64 = 0i64;
    let mut l2068: i32 = 0i32;
    let mut l2069: i64 = 0i64;
    let mut l2070: i64 = 0i64;
    let mut l2071: i32 = 0i32;
    let mut l2072: i64 = 0i64;
    let mut l2073: i64 = 0i64;
    let mut l2074: i32 = 0i32;
    let mut l2075: i64 = 0i64;
    let mut l2076: i64 = 0i64;
    let mut l2077: i32 = 0i32;
    let mut l2078: i64 = 0i64;
    let mut l2079: i64 = 0i64;
    let mut l2080: i32 = 0i32;
    let mut l2081: i64 = 0i64;
    let mut l2082: i64 = 0i64;
    let mut l2083: i32 = 0i32;
    let mut l2084: i64 = 0i64;
    let mut l2085: i64 = 0i64;
    let mut l2086: i32 = 0i32;
    let mut l2087: i64 = 0i64;
    let mut l2088: i64 = 0i64;
    let mut l2089: i32 = 0i32;
    let mut l2090: i64 = 0i64;
    let mut l2091: i64 = 0i64;
    let mut l2092: i32 = 0i32;
    let mut l2093: i64 = 0i64;
    let mut l2094: i64 = 0i64;
    let mut l2095: i32 = 0i32;
    let mut l2096: i64 = 0i64;
    let mut l2097: i64 = 0i64;
    let mut l2098: i32 = 0i32;
    let mut l2099: i64 = 0i64;
    let mut l2100: i64 = 0i64;
    let mut l2101: i32 = 0i32;
    let mut l2102: i64 = 0i64;
    let mut l2103: i64 = 0i64;
    let mut l2104: i32 = 0i32;
    let mut l2105: i64 = 0i64;
    let mut l2106: i64 = 0i64;
    let mut l2107: i32 = 0i32;
    let mut l2108: i64 = 0i64;
    let mut l2109: i64 = 0i64;
    let mut l2110: i32 = 0i32;
    let mut l2111: i64 = 0i64;
    let mut l2112: i64 = 0i64;
    let mut l2113: i32 = 0i32;
    let mut l2114: i64 = 0i64;
    let mut l2115: i64 = 0i64;
    let mut l2116: i32 = 0i32;
    let mut l2117: i64 = 0i64;
    let mut l2118: i64 = 0i64;
    let mut l2119: i32 = 0i32;
    let mut l2120: i64 = 0i64;
    let mut l2121: i64 = 0i64;
    let mut l2122: i32 = 0i32;
    let mut l2123: i64 = 0i64;
    let mut l2124: i64 = 0i64;
    let mut l2125: i32 = 0i32;
    let mut l2126: i64 = 0i64;
    let mut l2127: i64 = 0i64;
    let mut l2128: i32 = 0i32;
    let mut l2129: i64 = 0i64;
    let mut l2130: i64 = 0i64;
    let mut l2131: i32 = 0i32;
    let mut l2132: i64 = 0i64;
    let mut l2133: i64 = 0i64;
    let mut l2134: i32 = 0i32;
    let mut l2135: i64 = 0i64;
    let mut l2136: i64 = 0i64;
    let mut l2137: i32 = 0i32;
    let mut l2138: i64 = 0i64;
    let mut l2139: i64 = 0i64;
    let mut l2140: i32 = 0i32;
    let mut l2141: i64 = 0i64;
    let mut l2142: i64 = 0i64;
    let mut l2143: i32 = 0i32;
    let mut l2144: i64 = 0i64;
    let mut l2145: i64 = 0i64;
    let mut l2146: i32 = 0i32;
    let mut l2147: i64 = 0i64;
    let mut l2148: i64 = 0i64;
    let mut l2149: i32 = 0i32;
    let mut l2150: i64 = 0i64;
    let mut l2151: i64 = 0i64;
    let mut l2152: i32 = 0i32;
    let mut l2153: i64 = 0i64;
    let mut l2154: i64 = 0i64;
    let mut l2155: i32 = 0i32;
    let mut l2156: i64 = 0i64;
    let mut l2157: i64 = 0i64;
    let mut l2158: i32 = 0i32;
    let mut l2159: i64 = 0i64;
    let mut l2160: i64 = 0i64;
    let mut l2161: i32 = 0i32;
    let mut l2162: i64 = 0i64;
    let mut l2163: i64 = 0i64;
    let mut l2164: i32 = 0i32;
    let mut l2165: i64 = 0i64;
    let mut l2166: i64 = 0i64;
    let mut l2167: i32 = 0i32;
    let mut l2168: i64 = 0i64;
    let mut l2169: i64 = 0i64;
    let mut l2170: i32 = 0i32;
    let mut l2171: i64 = 0i64;
    let mut l2172: i64 = 0i64;
    let mut l2173: i32 = 0i32;
    let mut l2174: i64 = 0i64;
    let mut l2175: i64 = 0i64;
    let mut l2176: i32 = 0i32;
    let mut l2177: i64 = 0i64;
    let mut l2178: i64 = 0i64;
    let mut l2179: i32 = 0i32;
    let mut l2180: i64 = 0i64;
    let mut l2181: i64 = 0i64;
    let mut l2182: i32 = 0i32;
    let mut l2183: i64 = 0i64;
    let mut l2184: i64 = 0i64;
    let mut l2185: i32 = 0i32;
    let mut l2186: i64 = 0i64;
    let mut l2187: i64 = 0i64;
    let mut l2188: i32 = 0i32;
    let mut l2189: i64 = 0i64;
    let mut l2190: i64 = 0i64;
    let mut l2191: i32 = 0i32;
    let mut l2192: i64 = 0i64;
    let mut l2193: i64 = 0i64;
    let mut l2194: i32 = 0i32;
    let mut l2195: i64 = 0i64;
    let mut l2196: i64 = 0i64;
    let mut l2197: i32 = 0i32;
    let mut l2198: i64 = 0i64;
    let mut l2199: i64 = 0i64;
    let mut l2200: i32 = 0i32;
    let mut l2201: i64 = 0i64;
    let mut l2202: i64 = 0i64;
    let mut l2203: i32 = 0i32;
    let mut l2204: i64 = 0i64;
    let mut l2205: i64 = 0i64;
    let mut l2206: i32 = 0i32;
    let mut l2207: i64 = 0i64;
    let mut l2208: i64 = 0i64;
    let mut l2209: i32 = 0i32;
    let mut l2210: i64 = 0i64;
    let mut l2211: i64 = 0i64;
    let mut l2212: i32 = 0i32;
    let mut l2213: i64 = 0i64;
    let mut l2214: i64 = 0i64;
    let mut l2215: i32 = 0i32;
    let mut l2216: i64 = 0i64;
    let mut l2217: i64 = 0i64;
    let mut l2218: i32 = 0i32;
    let mut l2219: i64 = 0i64;
    let mut l2220: i64 = 0i64;
    let mut l2221: i32 = 0i32;
    let mut l2222: i64 = 0i64;
    let mut l2223: i64 = 0i64;
    let mut l2224: i32 = 0i32;
    let mut l2225: i64 = 0i64;
    let mut l2226: i64 = 0i64;
    let mut l2227: i32 = 0i32;
    let mut l2228: i64 = 0i64;
    let mut l2229: i64 = 0i64;
    let mut l2230: i32 = 0i32;
    let mut l2231: i64 = 0i64;
    let mut l2232: i64 = 0i64;
    let mut l2233: i32 = 0i32;
    let mut l2234: i64 = 0i64;
    let mut l2235: i64 = 0i64;
    let mut l2236: i32 = 0i32;
    let mut l2237: i64 = 0i64;
    let mut l2238: i64 = 0i64;
    let mut l2239: i32 = 0i32;
    let mut l2240: i64 = 0i64;
    let mut l2241: i64 = 0i64;
    let mut l2242: i32 = 0i32;
    let mut l2243: i64 = 0i64;
    let mut l2244: i64 = 0i64;
    let mut l2245: i32 = 0i32;
    let mut l2246: i64 = 0i64;
    let mut l2247: i64 = 0i64;
    let mut l2248: i32 = 0i32;
    let mut l2249: i64 = 0i64;
    let mut l2250: i64 = 0i64;
    let mut l2251: i32 = 0i32;
    let mut l2252: i64 = 0i64;
    let mut l2253: i64 = 0i64;
    let mut l2254: i32 = 0i32;
    let mut l2255: i64 = 0i64;
    let mut l2256: i64 = 0i64;
    let mut l2257: i32 = 0i32;
    let mut l2258: i64 = 0i64;
    let mut l2259: i64 = 0i64;
    let mut l2260: i32 = 0i32;
    let mut l2261: i64 = 0i64;
    let mut l2262: i64 = 0i64;
    let mut l2263: i32 = 0i32;
    let mut l2264: i64 = 0i64;
    let mut l2265: i64 = 0i64;
    let mut l2266: i32 = 0i32;
    let mut l2267: i64 = 0i64;
    let mut l2268: i64 = 0i64;
    let mut l2269: i32 = 0i32;
    let mut l2270: i64 = 0i64;
    let mut l2271: i64 = 0i64;
    let mut l2272: i32 = 0i32;
    let mut l2273: i64 = 0i64;
    let mut l2274: i64 = 0i64;
    let mut l2275: i32 = 0i32;
    let mut l2276: i64 = 0i64;
    let mut l2277: i64 = 0i64;
    let mut l2278: i32 = 0i32;
    let mut l2279: i64 = 0i64;
    let mut l2280: i64 = 0i64;
    let mut l2281: i32 = 0i32;
    let mut l2282: i64 = 0i64;
    let mut l2283: i64 = 0i64;
    let mut l2284: i32 = 0i32;
    let mut l2285: i64 = 0i64;
    let mut l2286: i64 = 0i64;
    let mut l2287: i32 = 0i32;
    let mut l2288: i64 = 0i64;
    let mut l2289: i64 = 0i64;
    let mut l2290: i32 = 0i32;
    let mut l2291: i64 = 0i64;
    let mut l2292: i64 = 0i64;
    let mut l2293: i32 = 0i32;
    let mut l2294: i64 = 0i64;
    let mut l2295: i64 = 0i64;
    let mut l2296: i32 = 0i32;
    let mut l2297: i64 = 0i64;
    let mut l2298: i64 = 0i64;
    let mut l2299: i32 = 0i32;
    let mut l2300: i64 = 0i64;
    let mut l2301: i64 = 0i64;
    let mut l2302: i32 = 0i32;
    let mut l2303: i64 = 0i64;
    let mut l2304: i64 = 0i64;
    let mut l2305: i32 = 0i32;
    let mut l2306: i64 = 0i64;
    let mut l2307: i64 = 0i64;
    let mut l2308: i32 = 0i32;
    let mut l2309: i64 = 0i64;
    let mut l2310: i64 = 0i64;
    let mut l2311: i32 = 0i32;
    let mut l2312: i64 = 0i64;
    let mut l2313: i64 = 0i64;
    let mut l2314: i32 = 0i32;
    let mut l2315: i64 = 0i64;
    let mut l2316: i64 = 0i64;
    let mut l2317: i32 = 0i32;
    let mut l2318: i64 = 0i64;
    let mut l2319: i64 = 0i64;
    let mut l2320: i32 = 0i32;
    let mut l2321: i64 = 0i64;
    let mut l2322: i64 = 0i64;
    let mut l2323: i32 = 0i32;
    let mut l2324: i64 = 0i64;
    let mut l2325: i64 = 0i64;
    let mut l2326: i32 = 0i32;
    let mut l2327: i64 = 0i64;
    let mut l2328: i64 = 0i64;
    let mut l2329: i32 = 0i32;
    let mut l2330: i64 = 0i64;
    let mut l2331: i64 = 0i64;
    let mut l2332: i32 = 0i32;
    let mut l2333: i64 = 0i64;
    let mut l2334: i64 = 0i64;
    let mut l2335: i32 = 0i32;
    let mut l2336: i64 = 0i64;
    let mut l2337: i64 = 0i64;
    let mut l2338: i32 = 0i32;
    let mut l2339: i64 = 0i64;
    let mut l2340: i64 = 0i64;
    let mut l2341: i32 = 0i32;
    let mut l2342: i64 = 0i64;
    let mut l2343: i64 = 0i64;
    let mut l2344: i32 = 0i32;
    let mut l2345: i64 = 0i64;
    let mut l2346: i64 = 0i64;
    let mut l2347: i32 = 0i32;
    let mut l2348: i64 = 0i64;
    let mut l2349: i64 = 0i64;
    let mut l2350: i32 = 0i32;
    let mut l2351: i64 = 0i64;
    let mut l2352: i64 = 0i64;
    let mut l2353: i32 = 0i32;
    let mut l2354: i64 = 0i64;
    let mut l2355: i64 = 0i64;
    let mut l2356: i32 = 0i32;
    let mut l2357: i64 = 0i64;
    let mut l2358: i64 = 0i64;
    let mut l2359: i32 = 0i32;
    let mut l2360: i64 = 0i64;
    let mut l2361: i64 = 0i64;
    let mut l2362: i32 = 0i32;
    let mut l2363: i64 = 0i64;
    let mut l2364: i64 = 0i64;
    let mut l2365: i32 = 0i32;
    let mut l2366: i64 = 0i64;
    let mut l2367: i64 = 0i64;
    let mut l2368: i32 = 0i32;
    let mut l2369: i64 = 0i64;
    let mut l2370: i64 = 0i64;
    let mut l2371: i32 = 0i32;
    let mut l2372: i64 = 0i64;
    let mut l2373: i64 = 0i64;
    let mut l2374: i32 = 0i32;
    let mut l2375: i64 = 0i64;
    let mut l2376: i64 = 0i64;
    let mut l2377: i32 = 0i32;
    let mut l2378: i64 = 0i64;
    let mut l2379: i64 = 0i64;
    let mut l2380: i32 = 0i32;
    let mut l2381: i64 = 0i64;
    let mut l2382: i64 = 0i64;
    let mut l2383: i32 = 0i32;
    let mut l2384: i64 = 0i64;
    let mut l2385: i64 = 0i64;
    let mut l2386: i32 = 0i32;
    let mut l2387: i64 = 0i64;
    let mut l2388: i64 = 0i64;
    let mut l2389: i32 = 0i32;
    let mut l2390: i64 = 0i64;
    let mut l2391: i64 = 0i64;
    let mut l2392: i32 = 0i32;
    let mut l2393: i64 = 0i64;
    let mut l2394: i64 = 0i64;
    let mut l2395: i32 = 0i32;
    let mut l2396: i64 = 0i64;
    let mut l2397: i64 = 0i64;
    let mut l2398: i32 = 0i32;
    let mut l2399: i64 = 0i64;
    let mut l2400: i64 = 0i64;
    let mut l2401: i32 = 0i32;
    let mut l2402: i64 = 0i64;
    let mut l2403: i64 = 0i64;
    let mut l2404: i32 = 0i32;
    let mut l2405: i64 = 0i64;
    let mut l2406: i64 = 0i64;
    let mut l2407: i32 = 0i32;
    let mut l2408: i64 = 0i64;
    let mut l2409: i64 = 0i64;
    let mut l2410: i32 = 0i32;
    let mut l2411: i64 = 0i64;
    let mut l2412: i64 = 0i64;
    let mut l2413: i32 = 0i32;
    let mut l2414: i64 = 0i64;
    let mut l2415: i64 = 0i64;
    let mut l2416: i32 = 0i32;
    let mut l2417: i64 = 0i64;
    let mut l2418: i64 = 0i64;
    let mut l2419: i32 = 0i32;
    let mut l2420: i64 = 0i64;
    let mut l2421: i64 = 0i64;
    let mut l2422: i32 = 0i32;
    let mut l2423: i64 = 0i64;
    let mut l2424: i64 = 0i64;
    let mut l2425: i32 = 0i32;
    let mut l2426: i64 = 0i64;
    let mut l2427: i64 = 0i64;
    let mut l2428: i32 = 0i32;
    let mut l2429: i64 = 0i64;
    let mut l2430: i64 = 0i64;
    let mut l2431: i32 = 0i32;
    let mut l2432: i64 = 0i64;
    let mut l2433: i64 = 0i64;
    let mut l2434: i32 = 0i32;
    let mut l2435: i64 = 0i64;
    let mut l2436: i64 = 0i64;
    let mut l2437: i32 = 0i32;
    let mut l2438: i64 = 0i64;
    let mut l2439: i64 = 0i64;
    let mut l2440: i32 = 0i32;
    let mut l2441: i64 = 0i64;
    let mut l2442: i64 = 0i64;
    let mut l2443: i32 = 0i32;
    let mut l2444: i64 = 0i64;
    let mut l2445: i64 = 0i64;
    let mut l2446: i32 = 0i32;
    let mut l2447: i64 = 0i64;
    let mut l2448: i64 = 0i64;
    let mut l2449: i32 = 0i32;
    let mut l2450: i64 = 0i64;
    let mut l2451: i64 = 0i64;
    let mut l2452: i32 = 0i32;
    let mut l2453: i64 = 0i64;
    let mut l2454: i64 = 0i64;
    let mut l2455: i32 = 0i32;
    let mut l2456: i64 = 0i64;
    let mut l2457: i64 = 0i64;
    let mut l2458: i32 = 0i32;
    let mut l2459: i64 = 0i64;
    let mut l2460: i64 = 0i64;
    let mut l2461: i32 = 0i32;
    let mut l2462: i64 = 0i64;
    let mut l2463: i64 = 0i64;
    let mut l2464: i32 = 0i32;
    let mut l2465: i64 = 0i64;
    let mut l2466: i64 = 0i64;
    let mut l2467: i32 = 0i32;
    let mut l2468: i64 = 0i64;
    let mut l2469: i64 = 0i64;
    let mut l2470: i32 = 0i32;
    let mut l2471: i64 = 0i64;
    let mut l2472: i64 = 0i64;
    let mut l2473: i32 = 0i32;
    let mut l2474: i64 = 0i64;
    let mut l2475: i64 = 0i64;
    let mut l2476: i32 = 0i32;
    let mut l2477: i64 = 0i64;
    let mut l2478: i64 = 0i64;
    let mut l2479: i32 = 0i32;
    let mut l2480: i64 = 0i64;
    let mut l2481: i64 = 0i64;
    let mut l2482: i32 = 0i32;
    let mut l2483: i64 = 0i64;
    let mut l2484: i64 = 0i64;
    let mut l2485: i32 = 0i32;
    let mut l2486: i64 = 0i64;
    let mut l2487: i64 = 0i64;
    let mut l2488: i32 = 0i32;
    let mut l2489: i64 = 0i64;
    let mut l2490: i64 = 0i64;
    let mut l2491: i32 = 0i32;
    let mut l2492: i64 = 0i64;
    let mut l2493: i64 = 0i64;
    let mut l2494: i32 = 0i32;
    let mut l2495: i64 = 0i64;
    let mut l2496: i64 = 0i64;
    let mut l2497: i32 = 0i32;
    let mut l2498: i64 = 0i64;
    let mut l2499: i64 = 0i64;
    let mut l2500: i32 = 0i32;
    let mut l2501: i64 = 0i64;
    let mut l2502: i64 = 0i64;
    let mut l2503: i32 = 0i32;
    let mut l2504: i64 = 0i64;
    let mut l2505: i64 = 0i64;
    let mut l2506: i32 = 0i32;
    let mut l2507: i64 = 0i64;
    let mut l2508: i64 = 0i64;
    let mut l2509: i32 = 0i32;
    let mut l2510: i64 = 0i64;
    let mut l2511: i64 = 0i64;
    let mut l2512: i32 = 0i32;
    let mut l2513: i64 = 0i64;
    let mut l2514: i64 = 0i64;
    let mut l2515: i32 = 0i32;
    let mut l2516: i64 = 0i64;
    let mut l2517: i64 = 0i64;
    let mut l2518: i32 = 0i32;
    let mut l2519: i64 = 0i64;
    let mut l2520: i64 = 0i64;
    let mut l2521: i32 = 0i32;
    let mut l2522: i64 = 0i64;
    let mut l2523: i64 = 0i64;
    let mut l2524: i32 = 0i32;
    let mut l2525: i64 = 0i64;
    let mut l2526: i64 = 0i64;
    let mut l2527: i32 = 0i32;
    let mut l2528: i64 = 0i64;
    let mut l2529: i64 = 0i64;
    let mut l2530: i32 = 0i32;
    let mut l2531: i64 = 0i64;
    let mut l2532: i64 = 0i64;
    let mut l2533: i32 = 0i32;
    let mut l2534: i64 = 0i64;
    let mut l2535: i64 = 0i64;
    let mut l2536: i32 = 0i32;
    let mut l2537: i64 = 0i64;
    let mut l2538: i64 = 0i64;
    let mut l2539: i32 = 0i32;
    let mut l2540: i64 = 0i64;
    let mut l2541: i64 = 0i64;
    let mut l2542: i32 = 0i32;
    let mut l2543: i64 = 0i64;
    let mut l2544: i64 = 0i64;
    let mut l2545: i32 = 0i32;
    let mut l2546: i64 = 0i64;
    let mut l2547: i64 = 0i64;
    let mut l2548: i32 = 0i32;
    let mut l2549: i64 = 0i64;
    let mut l2550: i64 = 0i64;
    let mut l2551: i32 = 0i32;
    let mut l2552: i64 = 0i64;
    let mut l2553: i64 = 0i64;
    let mut l2554: i32 = 0i32;
    let mut l2555: i64 = 0i64;
    let mut l2556: i64 = 0i64;
    let mut l2557: i32 = 0i32;
    let mut l2558: i64 = 0i64;
    let mut l2559: i64 = 0i64;
    let mut l2560: i32 = 0i32;
    let mut l2561: i64 = 0i64;
    let mut l2562: i64 = 0i64;
    let mut l2563: i32 = 0i32;
    let mut l2564: i64 = 0i64;
    let mut l2565: i64 = 0i64;
    let mut l2566: i32 = 0i32;
    let mut l2567: i64 = 0i64;
    let mut l2568: i64 = 0i64;
    let mut l2569: i32 = 0i32;
    let mut l2570: i64 = 0i64;
    let mut l2571: i64 = 0i64;
    let mut l2572: i32 = 0i32;
    let mut l2573: i64 = 0i64;
    let mut l2574: i64 = 0i64;
    let mut l2575: i32 = 0i32;
    let mut l2576: i64 = 0i64;
    let mut l2577: i64 = 0i64;
    let mut l2578: i32 = 0i32;
    let mut l2579: i64 = 0i64;
    let mut l2580: i64 = 0i64;
    let mut l2581: i32 = 0i32;
    let mut l2582: i64 = 0i64;
    let mut l2583: i64 = 0i64;
    let mut l2584: i32 = 0i32;
    let mut l2585: i64 = 0i64;
    let mut l2586: i64 = 0i64;
    let mut l2587: i32 = 0i32;
    let mut l2588: i64 = 0i64;
    let mut l2589: i64 = 0i64;
    let mut l2590: i32 = 0i32;
    let mut l2591: i64 = 0i64;
    let mut l2592: i64 = 0i64;
    let mut l2593: i32 = 0i32;
    let mut l2594: i64 = 0i64;
    let mut l2595: i64 = 0i64;
    let mut l2596: i32 = 0i32;
    let mut l2597: i64 = 0i64;
    let mut l2598: i64 = 0i64;
    let mut l2599: i32 = 0i32;
    let mut l2600: i64 = 0i64;
    let mut l2601: i64 = 0i64;
    let mut l2602: i32 = 0i32;
    let mut l2603: i64 = 0i64;
    let mut l2604: i64 = 0i64;
    let mut l2605: i32 = 0i32;
    let mut l2606: i64 = 0i64;
    let mut l2607: i64 = 0i64;
    let mut l2608: i32 = 0i32;
    let mut l2609: i64 = 0i64;
    let mut l2610: i64 = 0i64;
    let mut l2611: i32 = 0i32;
    let mut l2612: i64 = 0i64;
    let mut l2613: i64 = 0i64;
    let mut l2614: i32 = 0i32;
    let mut l2615: i64 = 0i64;
    let mut l2616: i64 = 0i64;
    let mut l2617: i32 = 0i32;
    let mut l2618: i64 = 0i64;
    let mut l2619: i64 = 0i64;
    let mut l2620: i32 = 0i32;
    let mut l2621: i64 = 0i64;
    let mut l2622: i64 = 0i64;
    let mut l2623: i32 = 0i32;
    let mut l2624: i64 = 0i64;
    let mut l2625: i64 = 0i64;
    let mut l2626: i32 = 0i32;
    let mut l2627: i64 = 0i64;
    let mut l2628: i64 = 0i64;
    let mut l2629: i32 = 0i32;
    let mut l2630: i64 = 0i64;
    let mut l2631: i64 = 0i64;
    let mut l2632: i32 = 0i32;
    let mut l2633: i64 = 0i64;
    let mut l2634: i64 = 0i64;
    let mut l2635: i32 = 0i32;
    let mut l2636: i64 = 0i64;
    let mut l2637: i64 = 0i64;
    let mut l2638: i32 = 0i32;
    let mut l2639: i64 = 0i64;
    let mut l2640: i64 = 0i64;
    let mut l2641: i32 = 0i32;
    let mut l2642: i64 = 0i64;
    let mut l2643: i64 = 0i64;
    let mut l2644: i32 = 0i32;
    let mut l2645: i64 = 0i64;
    let mut l2646: i64 = 0i64;
    let mut l2647: i32 = 0i32;
    let mut l2648: i64 = 0i64;
    let mut l2649: i64 = 0i64;
    let mut l2650: i32 = 0i32;
    let mut l2651: i64 = 0i64;
    let mut l2652: i64 = 0i64;
    let mut l2653: i32 = 0i32;
    let mut l2654: i64 = 0i64;
    let mut l2655: i64 = 0i64;
    let mut l2656: i32 = 0i32;
    let mut l2657: i64 = 0i64;
    let mut l2658: i64 = 0i64;
    let mut l2659: i32 = 0i32;
    let mut l2660: i64 = 0i64;
    let mut l2661: i64 = 0i64;
    let mut l2662: i32 = 0i32;
    let mut l2663: i64 = 0i64;
    let mut l2664: i64 = 0i64;
    let mut l2665: i32 = 0i32;
    let mut l2666: i64 = 0i64;
    let mut l2667: i64 = 0i64;
    let mut l2668: i32 = 0i32;
    let mut l2669: i64 = 0i64;
    let mut l2670: i64 = 0i64;
    let mut l2671: i32 = 0i32;
    let mut l2672: i64 = 0i64;
    let mut l2673: i64 = 0i64;
    let mut l2674: i32 = 0i32;
    let mut l2675: i64 = 0i64;
    let mut l2676: i64 = 0i64;
    let mut l2677: i32 = 0i32;
    let mut l2678: i64 = 0i64;
    let mut l2679: i64 = 0i64;
    let mut l2680: i32 = 0i32;
    let mut l2681: i64 = 0i64;
    let mut l2682: i64 = 0i64;
    let mut l2683: i32 = 0i32;
    let mut l2684: i64 = 0i64;
    let mut l2685: i64 = 0i64;
    let mut l2686: i32 = 0i32;
    let mut l2687: i64 = 0i64;
    let mut l2688: i64 = 0i64;
    let mut l2689: i32 = 0i32;
    let mut l2690: i64 = 0i64;
    let mut l2691: i64 = 0i64;
    let mut l2692: i32 = 0i32;
    let mut l2693: i64 = 0i64;
    let mut l2694: i64 = 0i64;
    let mut l2695: i32 = 0i32;
    let mut l2696: i64 = 0i64;
    let mut l2697: i64 = 0i64;
    let mut l2698: i32 = 0i32;
    let mut l2699: i64 = 0i64;
    let mut l2700: i64 = 0i64;
    let mut l2701: i32 = 0i32;
    let mut l2702: i64 = 0i64;
    let mut l2703: i64 = 0i64;
    let mut l2704: i32 = 0i32;
    let mut l2705: i64 = 0i64;
    let mut l2706: i64 = 0i64;
    let mut l2707: i32 = 0i32;
    let mut l2708: i64 = 0i64;
    let mut l2709: i64 = 0i64;
    let mut l2710: i32 = 0i32;
    let mut l2711: i64 = 0i64;
    let mut l2712: i64 = 0i64;
    let mut l2713: i32 = 0i32;
    let mut l2714: i64 = 0i64;
    let mut l2715: i64 = 0i64;
    let mut l2716: i32 = 0i32;
    let mut l2717: i64 = 0i64;
    let mut l2718: i64 = 0i64;
    let mut l2719: i32 = 0i32;
    let mut l2720: i64 = 0i64;
    let mut l2721: i64 = 0i64;
    let mut l2722: i32 = 0i32;
    let mut l2723: i64 = 0i64;
    let mut l2724: i64 = 0i64;
    let mut l2725: i32 = 0i32;
    let mut l2726: i64 = 0i64;
    let mut l2727: i64 = 0i64;
    let mut l2728: i32 = 0i32;
    let mut l2729: i64 = 0i64;
    let mut l2730: i64 = 0i64;
    let mut l2731: i32 = 0i32;
    let mut l2732: i64 = 0i64;
    let mut l2733: i64 = 0i64;
    let mut l2734: i32 = 0i32;
    let mut l2735: i64 = 0i64;
    let mut l2736: i64 = 0i64;
    let mut l2737: i32 = 0i32;
    let mut l2738: i64 = 0i64;
    let mut l2739: i64 = 0i64;
    let mut l2740: i32 = 0i32;
    let mut l2741: i64 = 0i64;
    let mut l2742: i64 = 0i64;
    let mut l2743: i32 = 0i32;
    let mut l2744: i64 = 0i64;
    let mut l2745: i64 = 0i64;
    let mut l2746: i32 = 0i32;
    let mut l2747: i64 = 0i64;
    let mut l2748: i64 = 0i64;
    let mut l2749: i32 = 0i32;
    let mut l2750: i64 = 0i64;
    let mut l2751: i64 = 0i64;
    let mut l2752: i32 = 0i32;
    let mut l2753: i64 = 0i64;
    let mut l2754: i64 = 0i64;
    let mut l2755: i32 = 0i32;
    let mut l2756: i64 = 0i64;
    let mut l2757: i64 = 0i64;
    let mut l2758: i32 = 0i32;
    let mut l2759: i64 = 0i64;
    let mut l2760: i64 = 0i64;
    let mut l2761: i32 = 0i32;
    let mut l2762: i64 = 0i64;
    let mut l2763: i64 = 0i64;
    let mut l2764: i32 = 0i32;
    let mut l2765: i64 = 0i64;
    let mut l2766: i64 = 0i64;
    let mut l2767: i32 = 0i32;
    let mut l2768: i64 = 0i64;
    let mut l2769: i64 = 0i64;
    let mut l2770: i32 = 0i32;
    let mut l2771: i64 = 0i64;
    let mut l2772: i64 = 0i64;
    let mut l2773: i32 = 0i32;
    let mut l2774: i64 = 0i64;
    let mut l2775: i64 = 0i64;
    let mut l2776: i32 = 0i32;
    let mut l2777: i64 = 0i64;
    let mut l2778: i64 = 0i64;
    let mut l2779: i32 = 0i32;
    let mut l2780: i64 = 0i64;
    let mut l2781: i64 = 0i64;
    let mut l2782: i32 = 0i32;
    let mut l2783: i64 = 0i64;
    let mut l2784: i64 = 0i64;
    let mut l2785: i32 = 0i32;
    let mut l2786: i64 = 0i64;
    let mut l2787: i64 = 0i64;
    let mut l2788: i32 = 0i32;
    let mut l2789: i64 = 0i64;
    let mut l2790: i64 = 0i64;
    let mut l2791: i32 = 0i32;
    let mut l2792: i64 = 0i64;
    let mut l2793: i64 = 0i64;
    let mut l2794: i32 = 0i32;
    let mut l2795: i64 = 0i64;
    let mut l2796: i64 = 0i64;
    let mut l2797: i32 = 0i32;
    let mut l2798: i64 = 0i64;
    let mut l2799: i64 = 0i64;
    let mut l2800: i32 = 0i32;
    let mut l2801: i64 = 0i64;
    let mut l2802: i64 = 0i64;
    let mut l2803: i32 = 0i32;
    let mut l2804: i64 = 0i64;
    let mut l2805: i64 = 0i64;
    let mut l2806: i32 = 0i32;
    let mut l2807: i64 = 0i64;
    let mut l2808: i64 = 0i64;
    let mut l2809: i32 = 0i32;
    let mut l2810: i64 = 0i64;
    let mut l2811: i64 = 0i64;
    let mut l2812: i32 = 0i32;
    let mut l2813: i64 = 0i64;
    let mut l2814: i64 = 0i64;
    let mut l2815: i32 = 0i32;
    let mut l2816: i64 = 0i64;
    let mut l2817: i64 = 0i64;
    let mut l2818: i32 = 0i32;
    let mut l2819: i64 = 0i64;
    let mut l2820: i64 = 0i64;
    let mut l2821: i32 = 0i32;
    let mut l2822: i64 = 0i64;
    let mut l2823: i64 = 0i64;
    let mut l2824: i32 = 0i32;
    let mut l2825: i64 = 0i64;
    let mut l2826: i64 = 0i64;
    let mut l2827: i32 = 0i32;
    let mut l2828: i64 = 0i64;
    let mut l2829: i64 = 0i64;
    let mut l2830: i32 = 0i32;
    let mut l2831: i64 = 0i64;
    let mut l2832: i64 = 0i64;
    let mut l2833: i32 = 0i32;
    let mut l2834: i64 = 0i64;
    let mut l2835: i64 = 0i64;
    let mut l2836: i32 = 0i32;
    let mut l2837: i64 = 0i64;
    let mut l2838: i64 = 0i64;
    let mut l2839: i32 = 0i32;
    let mut l2840: i64 = 0i64;
    let mut l2841: i64 = 0i64;
    let mut l2842: i32 = 0i32;
    let mut l2843: i64 = 0i64;
    let mut l2844: i64 = 0i64;
    let mut l2845: i32 = 0i32;
    let mut l2846: i64 = 0i64;
    let mut l2847: i64 = 0i64;
    let mut l2848: i32 = 0i32;
    let mut l2849: i64 = 0i64;
    let mut l2850: i64 = 0i64;
    let mut l2851: i32 = 0i32;
    let mut l2852: i64 = 0i64;
    let mut l2853: i64 = 0i64;
    let mut l2854: i32 = 0i32;
    let mut l2855: i64 = 0i64;
    let mut l2856: i64 = 0i64;
    let mut l2857: i32 = 0i32;
    let mut l2858: i64 = 0i64;
    let mut l2859: i64 = 0i64;
    let mut l2860: i32 = 0i32;
    let mut l2861: i64 = 0i64;
    let mut l2862: i64 = 0i64;
    let mut l2863: i32 = 0i32;
    let mut l2864: i64 = 0i64;
    let mut l2865: i64 = 0i64;
    let mut l2866: i32 = 0i32;
    let mut l2867: i64 = 0i64;
    let mut l2868: i64 = 0i64;
    let mut l2869: i32 = 0i32;
    let mut l2870: i64 = 0i64;
    let mut l2871: i64 = 0i64;
    let mut l2872: i32 = 0i32;
    let mut l2873: i64 = 0i64;
    let mut l2874: i64 = 0i64;
    let mut l2875: i32 = 0i32;
    let mut l2876: i64 = 0i64;
    let mut l2877: i64 = 0i64;
    let mut l2878: i32 = 0i32;
    let mut l2879: i64 = 0i64;
    let mut l2880: i64 = 0i64;
    let mut l2881: i32 = 0i32;
    let mut l2882: i64 = 0i64;
    let mut l2883: i64 = 0i64;
    let mut l2884: i32 = 0i32;
    let mut l2885: i64 = 0i64;
    let mut l2886: i64 = 0i64;
    let mut l2887: i32 = 0i32;
    let mut l2888: i64 = 0i64;
    let mut l2889: i64 = 0i64;
    let mut l2890: i32 = 0i32;
    let mut l2891: i64 = 0i64;
    let mut l2892: i64 = 0i64;
    let mut l2893: i32 = 0i32;
    let mut l2894: i64 = 0i64;
    let mut l2895: i64 = 0i64;
    let mut l2896: i32 = 0i32;
    let mut l2897: i64 = 0i64;
    let mut l2898: i64 = 0i64;
    let mut l2899: i32 = 0i32;
    let mut l2900: i64 = 0i64;
    let mut l2901: i64 = 0i64;
    let mut l2902: i32 = 0i32;
    let mut l2903: i64 = 0i64;
    let mut l2904: i64 = 0i64;
    let mut l2905: i32 = 0i32;
    let mut l2906: i64 = 0i64;
    let mut l2907: i64 = 0i64;
    let mut l2908: i32 = 0i32;
    let mut l2909: i64 = 0i64;
    let mut l2910: i64 = 0i64;
    let mut l2911: i32 = 0i32;
    let mut l2912: i64 = 0i64;
    let mut l2913: i64 = 0i64;
    let mut l2914: i32 = 0i32;
    let mut l2915: i64 = 0i64;
    let mut l2916: i64 = 0i64;
    let mut l2917: i32 = 0i32;
    let mut l2918: i64 = 0i64;
    let mut l2919: i64 = 0i64;
    let mut l2920: i32 = 0i32;
    let mut l2921: i64 = 0i64;
    let mut l2922: i64 = 0i64;
    let mut l2923: i32 = 0i32;
    let mut l2924: i64 = 0i64;
    let mut l2925: i64 = 0i64;
    let mut l2926: i32 = 0i32;
    let mut l2927: i64 = 0i64;
    let mut l2928: i64 = 0i64;
    let mut l2929: i32 = 0i32;
    let mut l2930: i64 = 0i64;
    let mut l2931: i64 = 0i64;
    let mut l2932: i32 = 0i32;
    let mut l2933: i64 = 0i64;
    let mut l2934: i64 = 0i64;
    let mut l2935: i32 = 0i32;
    let mut l2936: i64 = 0i64;
    let mut l2937: i64 = 0i64;
    let mut l2938: i32 = 0i32;
    let mut l2939: i64 = 0i64;
    let mut l2940: i64 = 0i64;
    let mut l2941: i32 = 0i32;
    let mut l2942: i64 = 0i64;
    let mut l2943: i64 = 0i64;
    let mut l2944: i32 = 0i32;
    let mut l2945: i64 = 0i64;
    let mut l2946: i64 = 0i64;
    let mut l2947: i32 = 0i32;
    let mut l2948: i64 = 0i64;
    let mut l2949: i64 = 0i64;
    let mut l2950: i32 = 0i32;
    let mut l2951: i64 = 0i64;
    let mut l2952: i64 = 0i64;
    let mut l2953: i32 = 0i32;
    let mut l2954: i64 = 0i64;
    let mut l2955: i64 = 0i64;
    let mut l2956: i32 = 0i32;
    let mut l2957: i64 = 0i64;
    let mut l2958: i64 = 0i64;
    let mut l2959: i32 = 0i32;
    let mut l2960: i64 = 0i64;
    let mut l2961: i64 = 0i64;
    let mut l2962: i32 = 0i32;
    let mut l2963: i64 = 0i64;
    let mut l2964: i64 = 0i64;
    let mut l2965: i32 = 0i32;
    let mut l2966: i64 = 0i64;
    let mut l2967: i64 = 0i64;
    let mut l2968: i32 = 0i32;
    let mut l2969: i64 = 0i64;
    let mut l2970: i64 = 0i64;
    let mut l2971: i32 = 0i32;
    let mut l2972: i64 = 0i64;
    let mut l2973: i64 = 0i64;
    let mut l2974: i32 = 0i32;
    let mut l2975: i64 = 0i64;
    let mut l2976: i64 = 0i64;
    let mut l2977: i32 = 0i32;
    let mut l2978: i64 = 0i64;
    let mut l2979: i64 = 0i64;
    let mut l2980: i32 = 0i32;
    let mut l2981: i64 = 0i64;
    let mut l2982: i64 = 0i64;
    let mut l2983: i32 = 0i32;
    let mut l2984: i64 = 0i64;
    let mut l2985: i64 = 0i64;
    let mut l2986: i32 = 0i32;
    let mut l2987: i64 = 0i64;
    let mut l2988: i64 = 0i64;
    let mut l2989: i32 = 0i32;
    let mut l2990: i64 = 0i64;
    let mut l2991: i64 = 0i64;
    let mut l2992: i32 = 0i32;
    let mut l2993: i64 = 0i64;
    let mut l2994: i64 = 0i64;
    let mut l2995: i32 = 0i32;
    let mut l2996: i64 = 0i64;
    let mut l2997: i64 = 0i64;
    let mut l2998: i32 = 0i32;
    let mut l2999: i64 = 0i64;
    let mut l3000: i64 = 0i64;
    let mut l3001: i32 = 0i32;
    let mut l3002: i64 = 0i64;
    let mut l3003: i64 = 0i64;
    let mut l3004: i32 = 0i32;
    let mut l3005: i64 = 0i64;
    let mut l3006: i64 = 0i64;
    let mut l3007: i32 = 0i32;
    let mut l3008: i64 = 0i64;
    let mut l3009: i64 = 0i64;
    let mut l3010: i32 = 0i32;
    let mut l3011: i64 = 0i64;
    let mut l3012: i64 = 0i64;
    let mut l3013: i32 = 0i32;
    let mut l3014: i64 = 0i64;
    let mut l3015: i64 = 0i64;
    let mut l3016: i32 = 0i32;
    let mut l3017: i64 = 0i64;
    let mut l3018: i64 = 0i64;
    let mut l3019: i32 = 0i32;
    let mut l3020: i64 = 0i64;
    let mut l3021: i64 = 0i64;
    let mut l3022: i32 = 0i32;
    let mut l3023: i64 = 0i64;
    let mut l3024: i64 = 0i64;
    let mut l3025: i32 = 0i32;
    let mut l3026: i64 = 0i64;
    let mut l3027: i64 = 0i64;
    let mut l3028: i32 = 0i32;
    let mut l3029: i64 = 0i64;
    let mut l3030: i64 = 0i64;
    let mut l3031: i32 = 0i32;
    let mut l3032: i64 = 0i64;
    let mut l3033: i64 = 0i64;
    let mut l3034: i32 = 0i32;
    let mut l3035: i64 = 0i64;
    let mut l3036: i64 = 0i64;
    let mut l3037: i32 = 0i32;
    let mut l3038: i64 = 0i64;
    let mut l3039: i64 = 0i64;
    let mut l3040: i32 = 0i32;
    let mut l3041: i64 = 0i64;
    let mut l3042: i64 = 0i64;
    let mut l3043: i32 = 0i32;
    let mut l3044: i64 = 0i64;
    let mut l3045: i64 = 0i64;
    let mut l3046: i32 = 0i32;
    let mut l3047: i64 = 0i64;
    let mut l3048: i64 = 0i64;
    let mut l3049: i32 = 0i32;
    let mut l3050: i64 = 0i64;
    let mut l3051: i64 = 0i64;
    let mut l3052: i32 = 0i32;
    let mut l3053: i64 = 0i64;
    let mut l3054: i64 = 0i64;
    let mut l3055: i32 = 0i32;
    let mut l3056: i64 = 0i64;
    let mut l3057: i64 = 0i64;
    let mut l3058: i32 = 0i32;
    let mut l3059: i64 = 0i64;
    let mut l3060: i64 = 0i64;
    let mut l3061: i32 = 0i32;
    let mut l3062: i64 = 0i64;
    let mut l3063: i64 = 0i64;
    let mut l3064: i32 = 0i32;
    let mut l3065: i64 = 0i64;
    let mut l3066: i64 = 0i64;
    let mut l3067: i32 = 0i32;
    let mut l3068: i64 = 0i64;
    let mut l3069: i64 = 0i64;
    let mut l3070: i32 = 0i32;
    let mut l3071: i64 = 0i64;
    let mut l3072: i64 = 0i64;
    let mut l3073: i32 = 0i32;
    let mut l3074: i64 = 0i64;
    let mut l3075: i64 = 0i64;
    let mut l3076: i32 = 0i32;
    let mut l3077: i64 = 0i64;
    let mut l3078: i64 = 0i64;
    let mut l3079: i32 = 0i32;
    let mut l3080: i64 = 0i64;
    let mut l3081: i64 = 0i64;
    let mut l3082: i32 = 0i32;
    let mut l3083: i64 = 0i64;
    let mut l3084: i64 = 0i64;
    let mut l3085: i32 = 0i32;
    let mut l3086: i64 = 0i64;
    let mut l3087: i64 = 0i64;
    let mut l3088: i32 = 0i32;
    let mut l3089: i64 = 0i64;
    let mut l3090: i64 = 0i64;
    let mut l3091: i32 = 0i32;
    let mut l3092: i64 = 0i64;
    let mut l3093: i64 = 0i64;
    let mut l3094: i32 = 0i32;
    let mut l3095: i64 = 0i64;
    let mut l3096: i64 = 0i64;
    let mut l3097: i32 = 0i32;
    let mut l3098: i64 = 0i64;
    let mut l3099: i64 = 0i64;
    let mut l3100: i32 = 0i32;
    let mut l3101: i64 = 0i64;
    let mut l3102: i64 = 0i64;
    let mut l3103: i32 = 0i32;
    let mut l3104: i64 = 0i64;
    let mut l3105: i64 = 0i64;
    let mut l3106: i32 = 0i32;
    let mut l3107: i64 = 0i64;
    let mut l3108: i64 = 0i64;
    let mut l3109: i32 = 0i32;
    let mut l3110: i64 = 0i64;
    let mut l3111: i64 = 0i64;
    let mut l3112: i32 = 0i32;
    let mut l3113: i64 = 0i64;
    let mut l3114: i64 = 0i64;
    let mut l3115: i32 = 0i32;
    let mut l3116: i64 = 0i64;
    let mut l3117: i64 = 0i64;
    let mut l3118: i32 = 0i32;
    let mut l3119: i64 = 0i64;
    let mut l3120: i64 = 0i64;
    let mut l3121: i32 = 0i32;
    let mut l3122: i64 = 0i64;
    let mut l3123: i64 = 0i64;
    let mut l3124: i32 = 0i32;
    let mut l3125: i64 = 0i64;
    let mut l3126: i64 = 0i64;
    let mut l3127: i32 = 0i32;
    let mut l3128: i64 = 0i64;
    let mut l3129: i64 = 0i64;
    let mut l3130: i32 = 0i32;
    let mut l3131: i64 = 0i64;
    let mut l3132: i64 = 0i64;
    let mut l3133: i32 = 0i32;
    let mut l3134: i64 = 0i64;
    let mut l3135: i64 = 0i64;
    let mut l3136: i32 = 0i32;
    let mut l3137: i64 = 0i64;
    let mut l3138: i64 = 0i64;
    let mut l3139: i32 = 0i32;
    let mut l3140: i64 = 0i64;
    let mut l3141: i64 = 0i64;
    let mut l3142: i32 = 0i32;
    let mut l3143: i64 = 0i64;
    let mut l3144: i64 = 0i64;
    let mut l3145: i32 = 0i32;
    let mut l3146: i64 = 0i64;
    let mut l3147: i64 = 0i64;
    let mut l3148: i32 = 0i32;
    let mut l3149: i64 = 0i64;
    let mut l3150: i64 = 0i64;
    let mut l3151: i32 = 0i32;
    let mut l3152: i64 = 0i64;
    let mut l3153: i64 = 0i64;
    let mut l3154: i32 = 0i32;
    let mut l3155: i64 = 0i64;
    let mut l3156: i64 = 0i64;
    let mut l3157: i32 = 0i32;
    let mut l3158: i64 = 0i64;
    let mut l3159: i64 = 0i64;
    let mut l3160: i32 = 0i32;
    let mut l3161: i64 = 0i64;
    let mut l3162: i64 = 0i64;
    let mut l3163: i32 = 0i32;
    let mut l3164: i64 = 0i64;
    let mut l3165: i64 = 0i64;
    let mut l3166: i32 = 0i32;
    let mut l3167: i64 = 0i64;
    let mut l3168: i64 = 0i64;
    let mut l3169: i32 = 0i32;
    let mut l3170: i64 = 0i64;
    let mut l3171: i64 = 0i64;
    let mut l3172: i32 = 0i32;
    let mut l3173: i64 = 0i64;
    let mut l3174: i64 = 0i64;
    let mut l3175: i32 = 0i32;
    let mut l3176: i64 = 0i64;
    let mut l3177: i64 = 0i64;
    let mut l3178: i32 = 0i32;
    let mut l3179: i64 = 0i64;
    let mut l3180: i64 = 0i64;
    let mut l3181: i32 = 0i32;
    let mut l3182: i64 = 0i64;
    let mut l3183: i64 = 0i64;
    let mut l3184: i32 = 0i32;
    let mut l3185: i64 = 0i64;
    let mut l3186: i64 = 0i64;
    let mut l3187: i32 = 0i32;
    let mut l3188: i64 = 0i64;
    let mut l3189: i64 = 0i64;
    let mut l3190: i32 = 0i32;
    let mut l3191: i64 = 0i64;
    let mut l3192: i64 = 0i64;
    let mut l3193: i32 = 0i32;
    let mut l3194: i64 = 0i64;
    let mut l3195: i64 = 0i64;
    let mut l3196: i32 = 0i32;
    let mut l3197: i64 = 0i64;
    let mut l3198: i64 = 0i64;
    let mut l3199: i32 = 0i32;
    let mut l3200: i64 = 0i64;
    let mut l3201: i64 = 0i64;
    let mut l3202: i32 = 0i32;
    let mut l3203: i64 = 0i64;
    let mut l3204: i64 = 0i64;
    let mut l3205: i32 = 0i32;
    let mut l3206: i64 = 0i64;
    let mut l3207: i64 = 0i64;
    let mut l3208: i32 = 0i32;
    let mut l3209: i64 = 0i64;
    let mut l3210: i64 = 0i64;
    let mut l3211: i32 = 0i32;
    let mut l3212: i64 = 0i64;
    let mut l3213: i64 = 0i64;
    let mut l3214: i32 = 0i32;
    let mut l3215: i64 = 0i64;
    let mut l3216: i64 = 0i64;
    let mut l3217: i32 = 0i32;
    let mut l3218: i64 = 0i64;
    let mut l3219: i64 = 0i64;
    let mut l3220: i32 = 0i32;
    let mut l3221: i64 = 0i64;
    let mut l3222: i64 = 0i64;
    let mut l3223: i32 = 0i32;
    let mut l3224: i64 = 0i64;
    let mut l3225: i64 = 0i64;
    let mut l3226: i32 = 0i32;
    let mut l3227: i64 = 0i64;
    let mut l3228: i64 = 0i64;
    let mut l3229: i32 = 0i32;
    let mut l3230: i64 = 0i64;
    let mut l3231: i64 = 0i64;
    let mut l3232: i32 = 0i32;
    let mut l3233: i64 = 0i64;
    let mut l3234: i64 = 0i64;
    let mut l3235: i32 = 0i32;
    let mut l3236: i64 = 0i64;
    let mut l3237: i64 = 0i64;
    let mut l3238: i32 = 0i32;
    let mut l3239: i64 = 0i64;
    let mut l3240: i64 = 0i64;
    let mut l3241: i32 = 0i32;
    let mut l3242: i64 = 0i64;
    let mut l3243: i64 = 0i64;
    let mut l3244: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    vm.set_mapped_i32(g_map, 1usize, 0i32)?;
    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
    vm.set_mapped_i32(g_map, 3usize, 2i32)?;
    vm.set_mapped_i32(g_map, 4usize, 3i32)?;
    vm.set_mapped_i32(g_map, 5usize, 4i32)?;
    vm.set_mapped_i32(g_map, 6usize, 6i32)?;
    vm.set_mapped_i32(g_map, 7usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 8usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 9usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 10usize, l8)?;
    vm.set_mapped_i32(g_map, 11usize, 5i32)?;
    vm.set_mapped_i32(g_map, 12usize, 8i32)?;
    vm.set_mapped_i32(g_map, 13usize, 9i32)?;
    vm.set_mapped_i32(g_map, 14usize, 10i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 15usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 16usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 17usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 18usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 19usize, l23)?;
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    vm.set_mapped_i32(g_map, 20usize, l27)?;
    l28 = 0i32;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l28)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    vm.set_mapped_i32(g_map, 21usize, l32)?;
    l33 = 1i32;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    vm.set_mapped_i32(g_map, 22usize, l37)?;
    l38 = 1114116i64;
    vm.deduct_1(host)?;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 23usize, l40)?;
    l41 = 1114118i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 24usize, l43)?;
    l44 = 1114119i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 25usize, l46)?;
    l47 = 1114122i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 26usize, l49)?;
    l50 = 1114123i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 27usize, l52)?;
    l53 = 1114239i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 28usize, l55)?;
    l56 = 1114302i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 29usize, l58)?;
    l59 = 1114303i64;
    l60 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l61 = s_i32_0;
    ops::i64_store(vm, 0, l61, 0u32, l59)?;
    ops::i64_store(vm, 0, l61, 8u32, l60)?;
    vm.set_mapped_i32(g_map, 30usize, l61)?;
    l62 = 1114304i64;
    l63 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l64 = s_i32_0;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    vm.set_mapped_i32(g_map, 31usize, l64)?;
    l65 = 1114307i64;
    l66 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l67 = s_i32_0;
    ops::i64_store(vm, 0, l67, 0u32, l65)?;
    ops::i64_store(vm, 0, l67, 8u32, l66)?;
    vm.set_mapped_i32(g_map, 32usize, l67)?;
    l68 = 1114315i64;
    l69 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l70 = s_i32_0;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    vm.set_mapped_i32(g_map, 33usize, l70)?;
    l71 = 1114316i64;
    l72 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    vm.set_mapped_i32(g_map, 34usize, l73)?;
    l74 = 1114318i64;
    l75 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i64_store(vm, 0, l76, 0u32, l74)?;
    ops::i64_store(vm, 0, l76, 8u32, l75)?;
    vm.set_mapped_i32(g_map, 35usize, l76)?;
    l77 = 1114319i64;
    l78 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l79 = s_i32_0;
    ops::i64_store(vm, 0, l79, 0u32, l77)?;
    ops::i64_store(vm, 0, l79, 8u32, l78)?;
    vm.set_mapped_i32(g_map, 36usize, l79)?;
    l80 = 1114347i64;
    l81 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l82 = s_i32_0;
    ops::i64_store(vm, 0, l82, 0u32, l80)?;
    ops::i64_store(vm, 0, l82, 8u32, l81)?;
    vm.set_mapped_i32(g_map, 37usize, l82)?;
    l83 = 1114348i64;
    l84 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l85 = s_i32_0;
    ops::i64_store(vm, 0, l85, 0u32, l83)?;
    ops::i64_store(vm, 0, l85, 8u32, l84)?;
    vm.set_mapped_i32(g_map, 38usize, l85)?;
    l86 = 1114358i64;
    l87 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l88 = s_i32_0;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    vm.set_mapped_i32(g_map, 39usize, l88)?;
    l89 = 1114359i64;
    l90 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i64_store(vm, 0, l91, 0u32, l89)?;
    ops::i64_store(vm, 0, l91, 8u32, l90)?;
    vm.set_mapped_i32(g_map, 40usize, l91)?;
    l92 = 1114360i64;
    l93 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    vm.set_mapped_i32(g_map, 41usize, l94)?;
    l95 = 1114361i64;
    l96 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l97 = s_i32_0;
    ops::i64_store(vm, 0, l97, 0u32, l95)?;
    ops::i64_store(vm, 0, l97, 8u32, l96)?;
    vm.set_mapped_i32(g_map, 42usize, l97)?;
    l98 = 1114362i64;
    l99 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l100 = s_i32_0;
    ops::i64_store(vm, 0, l100, 0u32, l98)?;
    ops::i64_store(vm, 0, l100, 8u32, l99)?;
    vm.set_mapped_i32(g_map, 43usize, l100)?;
    l101 = 1114363i64;
    l102 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l103 = s_i32_0;
    ops::i64_store(vm, 0, l103, 0u32, l101)?;
    ops::i64_store(vm, 0, l103, 8u32, l102)?;
    vm.set_mapped_i32(g_map, 44usize, l103)?;
    l104 = 1114367i64;
    l105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l106 = s_i32_0;
    ops::i64_store(vm, 0, l106, 0u32, l104)?;
    ops::i64_store(vm, 0, l106, 8u32, l105)?;
    vm.set_mapped_i32(g_map, 45usize, l106)?;
    l107 = 1114368i64;
    l108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l109 = s_i32_0;
    ops::i64_store(vm, 0, l109, 0u32, l107)?;
    ops::i64_store(vm, 0, l109, 8u32, l108)?;
    vm.set_mapped_i32(g_map, 46usize, l109)?;
    l110 = 1114370i64;
    l111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l112 = s_i32_0;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    vm.set_mapped_i32(g_map, 47usize, l112)?;
    l113 = 1114371i64;
    l114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l115 = s_i32_0;
    ops::i64_store(vm, 0, l115, 0u32, l113)?;
    ops::i64_store(vm, 0, l115, 8u32, l114)?;
    vm.set_mapped_i32(g_map, 48usize, l115)?;
    l116 = 1114372i64;
    l117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l118 = s_i32_0;
    ops::i64_store(vm, 0, l118, 0u32, l116)?;
    ops::i64_store(vm, 0, l118, 8u32, l117)?;
    vm.set_mapped_i32(g_map, 49usize, l118)?;
    l119 = 1114373i64;
    l120 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l121 = s_i32_0;
    ops::i64_store(vm, 0, l121, 0u32, l119)?;
    ops::i64_store(vm, 0, l121, 8u32, l120)?;
    vm.set_mapped_i32(g_map, 50usize, l121)?;
    l122 = 1114374i64;
    l123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l124 = s_i32_0;
    ops::i64_store(vm, 0, l124, 0u32, l122)?;
    ops::i64_store(vm, 0, l124, 8u32, l123)?;
    vm.set_mapped_i32(g_map, 51usize, l124)?;
    l125 = 1114375i64;
    l126 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l127 = s_i32_0;
    ops::i64_store(vm, 0, l127, 0u32, l125)?;
    ops::i64_store(vm, 0, l127, 8u32, l126)?;
    vm.set_mapped_i32(g_map, 52usize, l127)?;
    l128 = 1114376i64;
    l129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i64_store(vm, 0, l130, 0u32, l128)?;
    ops::i64_store(vm, 0, l130, 8u32, l129)?;
    vm.set_mapped_i32(g_map, 53usize, l130)?;
    l131 = 1114380i64;
    l132 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l133 = s_i32_0;
    ops::i64_store(vm, 0, l133, 0u32, l131)?;
    ops::i64_store(vm, 0, l133, 8u32, l132)?;
    vm.set_mapped_i32(g_map, 54usize, l133)?;
    l134 = 1114381i64;
    l135 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l136 = s_i32_0;
    ops::i64_store(vm, 0, l136, 0u32, l134)?;
    ops::i64_store(vm, 0, l136, 8u32, l135)?;
    vm.set_mapped_i32(g_map, 55usize, l136)?;
    l137 = 1114382i64;
    l138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l139 = s_i32_0;
    ops::i64_store(vm, 0, l139, 0u32, l137)?;
    ops::i64_store(vm, 0, l139, 8u32, l138)?;
    vm.set_mapped_i32(g_map, 56usize, l139)?;
    l140 = 1114383i64;
    l141 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l142 = s_i32_0;
    ops::i64_store(vm, 0, l142, 0u32, l140)?;
    ops::i64_store(vm, 0, l142, 8u32, l141)?;
    vm.set_mapped_i32(g_map, 57usize, l142)?;
    l143 = 1114386i64;
    l144 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l145 = s_i32_0;
    ops::i64_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    vm.set_mapped_i32(g_map, 58usize, l145)?;
    l146 = 1114387i64;
    l147 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l148 = s_i32_0;
    ops::i64_store(vm, 0, l148, 0u32, l146)?;
    ops::i64_store(vm, 0, l148, 8u32, l147)?;
    vm.set_mapped_i32(g_map, 59usize, l148)?;
    l149 = 1114388i64;
    l150 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l151 = s_i32_0;
    ops::i64_store(vm, 0, l151, 0u32, l149)?;
    ops::i64_store(vm, 0, l151, 8u32, l150)?;
    vm.set_mapped_i32(g_map, 60usize, l151)?;
    l152 = 1114390i64;
    l153 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l154 = s_i32_0;
    ops::i64_store(vm, 0, l154, 0u32, l152)?;
    ops::i64_store(vm, 0, l154, 8u32, l153)?;
    vm.set_mapped_i32(g_map, 61usize, l154)?;
    l155 = 1114391i64;
    l156 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l157 = s_i32_0;
    ops::i64_store(vm, 0, l157, 0u32, l155)?;
    ops::i64_store(vm, 0, l157, 8u32, l156)?;
    vm.set_mapped_i32(g_map, 62usize, l157)?;
    l158 = 1114392i64;
    l159 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l160 = s_i32_0;
    ops::i64_store(vm, 0, l160, 0u32, l158)?;
    ops::i64_store(vm, 0, l160, 8u32, l159)?;
    vm.set_mapped_i32(g_map, 63usize, l160)?;
    l161 = 1114408i64;
    l162 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l163 = s_i32_0;
    ops::i64_store(vm, 0, l163, 0u32, l161)?;
    ops::i64_store(vm, 0, l163, 8u32, l162)?;
    vm.set_mapped_i32(g_map, 64usize, l163)?;
    l164 = 1114410i64;
    l165 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l166 = s_i32_0;
    ops::i64_store(vm, 0, l166, 0u32, l164)?;
    ops::i64_store(vm, 0, l166, 8u32, l165)?;
    vm.set_mapped_i32(g_map, 65usize, l166)?;
    l167 = 1114411i64;
    l168 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l169 = s_i32_0;
    ops::i64_store(vm, 0, l169, 0u32, l167)?;
    ops::i64_store(vm, 0, l169, 8u32, l168)?;
    vm.set_mapped_i32(g_map, 66usize, l169)?;
    l170 = 1114412i64;
    l171 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l172 = s_i32_0;
    ops::i64_store(vm, 0, l172, 0u32, l170)?;
    ops::i64_store(vm, 0, l172, 8u32, l171)?;
    vm.set_mapped_i32(g_map, 67usize, l172)?;
    l173 = 1114413i64;
    l174 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l175 = s_i32_0;
    ops::i64_store(vm, 0, l175, 0u32, l173)?;
    ops::i64_store(vm, 0, l175, 8u32, l174)?;
    vm.set_mapped_i32(g_map, 68usize, l175)?;
    l176 = 1114414i64;
    l177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l178 = s_i32_0;
    ops::i64_store(vm, 0, l178, 0u32, l176)?;
    ops::i64_store(vm, 0, l178, 8u32, l177)?;
    vm.set_mapped_i32(g_map, 69usize, l178)?;
    l179 = 1114415i64;
    l180 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l181 = s_i32_0;
    ops::i64_store(vm, 0, l181, 0u32, l179)?;
    ops::i64_store(vm, 0, l181, 8u32, l180)?;
    vm.set_mapped_i32(g_map, 70usize, l181)?;
    l182 = 1114418i64;
    l183 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l184 = s_i32_0;
    ops::i64_store(vm, 0, l184, 0u32, l182)?;
    ops::i64_store(vm, 0, l184, 8u32, l183)?;
    vm.set_mapped_i32(g_map, 71usize, l184)?;
    l185 = 1114420i64;
    l186 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l187 = s_i32_0;
    ops::i64_store(vm, 0, l187, 0u32, l185)?;
    ops::i64_store(vm, 0, l187, 8u32, l186)?;
    vm.set_mapped_i32(g_map, 72usize, l187)?;
    l188 = 1114422i64;
    l189 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l190 = s_i32_0;
    ops::i64_store(vm, 0, l190, 0u32, l188)?;
    ops::i64_store(vm, 0, l190, 8u32, l189)?;
    vm.set_mapped_i32(g_map, 73usize, l190)?;
    l191 = 1114423i64;
    l192 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l193 = s_i32_0;
    ops::i64_store(vm, 0, l193, 0u32, l191)?;
    ops::i64_store(vm, 0, l193, 8u32, l192)?;
    vm.set_mapped_i32(g_map, 74usize, l193)?;
    l194 = 1114424i64;
    l195 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l196 = s_i32_0;
    ops::i64_store(vm, 0, l196, 0u32, l194)?;
    ops::i64_store(vm, 0, l196, 8u32, l195)?;
    vm.set_mapped_i32(g_map, 75usize, l196)?;
    l197 = 1114425i64;
    l198 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l199 = s_i32_0;
    ops::i64_store(vm, 0, l199, 0u32, l197)?;
    ops::i64_store(vm, 0, l199, 8u32, l198)?;
    vm.set_mapped_i32(g_map, 76usize, l199)?;
    l200 = 1114426i64;
    l201 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l202 = s_i32_0;
    ops::i64_store(vm, 0, l202, 0u32, l200)?;
    ops::i64_store(vm, 0, l202, 8u32, l201)?;
    vm.set_mapped_i32(g_map, 77usize, l202)?;
    l203 = 1114427i64;
    l204 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l205 = s_i32_0;
    ops::i64_store(vm, 0, l205, 0u32, l203)?;
    ops::i64_store(vm, 0, l205, 8u32, l204)?;
    vm.set_mapped_i32(g_map, 78usize, l205)?;
    l206 = 1114428i64;
    l207 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l208 = s_i32_0;
    ops::i64_store(vm, 0, l208, 0u32, l206)?;
    ops::i64_store(vm, 0, l208, 8u32, l207)?;
    vm.set_mapped_i32(g_map, 79usize, l208)?;
    l209 = 1114452i64;
    l210 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l211 = s_i32_0;
    ops::i64_store(vm, 0, l211, 0u32, l209)?;
    ops::i64_store(vm, 0, l211, 8u32, l210)?;
    vm.set_mapped_i32(g_map, 80usize, l211)?;
    l212 = 1114453i64;
    l213 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l214 = s_i32_0;
    ops::i64_store(vm, 0, l214, 0u32, l212)?;
    ops::i64_store(vm, 0, l214, 8u32, l213)?;
    vm.set_mapped_i32(g_map, 81usize, l214)?;
    l215 = 1114500i64;
    l216 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l217 = s_i32_0;
    ops::i64_store(vm, 0, l217, 0u32, l215)?;
    ops::i64_store(vm, 0, l217, 8u32, l216)?;
    vm.set_mapped_i32(g_map, 82usize, l217)?;
    l218 = 1114501i64;
    l219 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l220 = s_i32_0;
    ops::i64_store(vm, 0, l220, 0u32, l218)?;
    ops::i64_store(vm, 0, l220, 8u32, l219)?;
    vm.set_mapped_i32(g_map, 83usize, l220)?;
    l221 = 1114502i64;
    l222 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l223 = s_i32_0;
    ops::i64_store(vm, 0, l223, 0u32, l221)?;
    ops::i64_store(vm, 0, l223, 8u32, l222)?;
    vm.set_mapped_i32(g_map, 84usize, l223)?;
    l224 = 1114503i64;
    l225 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l226 = s_i32_0;
    ops::i64_store(vm, 0, l226, 0u32, l224)?;
    ops::i64_store(vm, 0, l226, 8u32, l225)?;
    vm.set_mapped_i32(g_map, 85usize, l226)?;
    l227 = 1114505i64;
    l228 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l229 = s_i32_0;
    ops::i64_store(vm, 0, l229, 0u32, l227)?;
    ops::i64_store(vm, 0, l229, 8u32, l228)?;
    vm.set_mapped_i32(g_map, 86usize, l229)?;
    l230 = 1114506i64;
    l231 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l232 = s_i32_0;
    ops::i64_store(vm, 0, l232, 0u32, l230)?;
    ops::i64_store(vm, 0, l232, 8u32, l231)?;
    vm.set_mapped_i32(g_map, 87usize, l232)?;
    l233 = 1114507i64;
    l234 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l235 = s_i32_0;
    ops::i64_store(vm, 0, l235, 0u32, l233)?;
    ops::i64_store(vm, 0, l235, 8u32, l234)?;
    vm.set_mapped_i32(g_map, 88usize, l235)?;
    l236 = 1114508i64;
    l237 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l238 = s_i32_0;
    ops::i64_store(vm, 0, l238, 0u32, l236)?;
    ops::i64_store(vm, 0, l238, 8u32, l237)?;
    vm.set_mapped_i32(g_map, 89usize, l238)?;
    l239 = 1114509i64;
    l240 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l241 = s_i32_0;
    ops::i64_store(vm, 0, l241, 0u32, l239)?;
    ops::i64_store(vm, 0, l241, 8u32, l240)?;
    vm.set_mapped_i32(g_map, 90usize, l241)?;
    l242 = 1114623i64;
    l243 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l244 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l244, 0u32, l242)?;
    ops::i64_store(vm, 0, l244, 8u32, l243)?;
    vm.set_mapped_i32(g_map, 91usize, l244)?;
    l245 = 1114624i64;
    l246 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l247 = s_i32_0;
    ops::i64_store(vm, 0, l247, 0u32, l245)?;
    ops::i64_store(vm, 0, l247, 8u32, l246)?;
    vm.set_mapped_i32(g_map, 92usize, l247)?;
    l248 = 1114625i64;
    l249 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l250 = s_i32_0;
    ops::i64_store(vm, 0, l250, 0u32, l248)?;
    ops::i64_store(vm, 0, l250, 8u32, l249)?;
    vm.set_mapped_i32(g_map, 93usize, l250)?;
    l251 = 1114626i64;
    l252 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l253 = s_i32_0;
    ops::i64_store(vm, 0, l253, 0u32, l251)?;
    ops::i64_store(vm, 0, l253, 8u32, l252)?;
    vm.set_mapped_i32(g_map, 94usize, l253)?;
    l254 = 1114627i64;
    l255 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l256 = s_i32_0;
    ops::i64_store(vm, 0, l256, 0u32, l254)?;
    ops::i64_store(vm, 0, l256, 8u32, l255)?;
    vm.set_mapped_i32(g_map, 95usize, l256)?;
    l257 = 1114628i64;
    l258 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l259 = s_i32_0;
    ops::i64_store(vm, 0, l259, 0u32, l257)?;
    ops::i64_store(vm, 0, l259, 8u32, l258)?;
    vm.set_mapped_i32(g_map, 96usize, l259)?;
    l260 = 1114629i64;
    l261 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l262 = s_i32_0;
    ops::i64_store(vm, 0, l262, 0u32, l260)?;
    ops::i64_store(vm, 0, l262, 8u32, l261)?;
    vm.set_mapped_i32(g_map, 97usize, l262)?;
    l263 = 1114630i64;
    l264 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l265 = s_i32_0;
    ops::i64_store(vm, 0, l265, 0u32, l263)?;
    ops::i64_store(vm, 0, l265, 8u32, l264)?;
    vm.set_mapped_i32(g_map, 98usize, l265)?;
    l266 = 1114647i64;
    l267 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l268 = s_i32_0;
    ops::i64_store(vm, 0, l268, 0u32, l266)?;
    ops::i64_store(vm, 0, l268, 8u32, l267)?;
    vm.set_mapped_i32(g_map, 99usize, l268)?;
    l269 = 1114651i64;
    l270 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l271 = s_i32_0;
    ops::i64_store(vm, 0, l271, 0u32, l269)?;
    ops::i64_store(vm, 0, l271, 8u32, l270)?;
    vm.set_mapped_i32(g_map, 100usize, l271)?;
    l272 = 1114652i64;
    l273 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l274 = s_i32_0;
    ops::i64_store(vm, 0, l274, 0u32, l272)?;
    ops::i64_store(vm, 0, l274, 8u32, l273)?;
    vm.set_mapped_i32(g_map, 101usize, l274)?;
    l275 = 1114653i64;
    l276 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l277 = s_i32_0;
    ops::i64_store(vm, 0, l277, 0u32, l275)?;
    ops::i64_store(vm, 0, l277, 8u32, l276)?;
    vm.set_mapped_i32(g_map, 102usize, l277)?;
    l278 = 1114654i64;
    l279 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l280 = s_i32_0;
    ops::i64_store(vm, 0, l280, 0u32, l278)?;
    ops::i64_store(vm, 0, l280, 8u32, l279)?;
    vm.set_mapped_i32(g_map, 103usize, l280)?;
    l281 = 1114655i64;
    l282 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l283 = s_i32_0;
    ops::i64_store(vm, 0, l283, 0u32, l281)?;
    ops::i64_store(vm, 0, l283, 8u32, l282)?;
    vm.set_mapped_i32(g_map, 104usize, l283)?;
    l284 = 1114656i64;
    l285 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l286 = s_i32_0;
    ops::i64_store(vm, 0, l286, 0u32, l284)?;
    ops::i64_store(vm, 0, l286, 8u32, l285)?;
    vm.set_mapped_i32(g_map, 105usize, l286)?;
    l287 = 1114657i64;
    l288 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l289 = s_i32_0;
    ops::i64_store(vm, 0, l289, 0u32, l287)?;
    ops::i64_store(vm, 0, l289, 8u32, l288)?;
    vm.set_mapped_i32(g_map, 106usize, l289)?;
    l290 = 1114658i64;
    l291 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l292 = s_i32_0;
    ops::i64_store(vm, 0, l292, 0u32, l290)?;
    ops::i64_store(vm, 0, l292, 8u32, l291)?;
    vm.set_mapped_i32(g_map, 107usize, l292)?;
    l293 = 1114659i64;
    l294 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l295 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l295, 0u32, l293)?;
    ops::i64_store(vm, 0, l295, 8u32, l294)?;
    vm.set_mapped_i32(g_map, 108usize, l295)?;
    l296 = 1114660i64;
    l297 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l298 = s_i32_0;
    ops::i64_store(vm, 0, l298, 0u32, l296)?;
    ops::i64_store(vm, 0, l298, 8u32, l297)?;
    vm.set_mapped_i32(g_map, 109usize, l298)?;
    l299 = 1114661i64;
    l300 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l301 = s_i32_0;
    ops::i64_store(vm, 0, l301, 0u32, l299)?;
    ops::i64_store(vm, 0, l301, 8u32, l300)?;
    vm.set_mapped_i32(g_map, 110usize, l301)?;
    l302 = 1114662i64;
    l303 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l304 = s_i32_0;
    ops::i64_store(vm, 0, l304, 0u32, l302)?;
    ops::i64_store(vm, 0, l304, 8u32, l303)?;
    vm.set_mapped_i32(g_map, 111usize, l304)?;
    l305 = 1114663i64;
    l306 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l307 = s_i32_0;
    ops::i64_store(vm, 0, l307, 0u32, l305)?;
    ops::i64_store(vm, 0, l307, 8u32, l306)?;
    vm.set_mapped_i32(g_map, 112usize, l307)?;
    l308 = 1114664i64;
    l309 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l310 = s_i32_0;
    ops::i64_store(vm, 0, l310, 0u32, l308)?;
    ops::i64_store(vm, 0, l310, 8u32, l309)?;
    vm.set_mapped_i32(g_map, 113usize, l310)?;
    l311 = 1114665i64;
    l312 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l313 = s_i32_0;
    ops::i64_store(vm, 0, l313, 0u32, l311)?;
    ops::i64_store(vm, 0, l313, 8u32, l312)?;
    vm.set_mapped_i32(g_map, 114usize, l313)?;
    l314 = 1114666i64;
    l315 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l316 = s_i32_0;
    ops::i64_store(vm, 0, l316, 0u32, l314)?;
    ops::i64_store(vm, 0, l316, 8u32, l315)?;
    vm.set_mapped_i32(g_map, 115usize, l316)?;
    l317 = 1114667i64;
    l318 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l319 = s_i32_0;
    ops::i64_store(vm, 0, l319, 0u32, l317)?;
    ops::i64_store(vm, 0, l319, 8u32, l318)?;
    vm.set_mapped_i32(g_map, 116usize, l319)?;
    l320 = 1114668i64;
    l321 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l322 = s_i32_0;
    ops::i64_store(vm, 0, l322, 0u32, l320)?;
    ops::i64_store(vm, 0, l322, 8u32, l321)?;
    vm.set_mapped_i32(g_map, 117usize, l322)?;
    l323 = 1114669i64;
    l324 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l325 = s_i32_0;
    ops::i64_store(vm, 0, l325, 0u32, l323)?;
    ops::i64_store(vm, 0, l325, 8u32, l324)?;
    vm.set_mapped_i32(g_map, 118usize, l325)?;
    l326 = 1114670i64;
    l327 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l328 = s_i32_0;
    ops::i64_store(vm, 0, l328, 0u32, l326)?;
    ops::i64_store(vm, 0, l328, 8u32, l327)?;
    vm.set_mapped_i32(g_map, 119usize, l328)?;
    l329 = 1114671i64;
    l330 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l331 = s_i32_0;
    ops::i64_store(vm, 0, l331, 0u32, l329)?;
    ops::i64_store(vm, 0, l331, 8u32, l330)?;
    vm.set_mapped_i32(g_map, 120usize, l331)?;
    l332 = 1114672i64;
    l333 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l334 = s_i32_0;
    ops::i64_store(vm, 0, l334, 0u32, l332)?;
    ops::i64_store(vm, 0, l334, 8u32, l333)?;
    vm.set_mapped_i32(g_map, 121usize, l334)?;
    l335 = 1114673i64;
    l336 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l337 = s_i32_0;
    ops::i64_store(vm, 0, l337, 0u32, l335)?;
    ops::i64_store(vm, 0, l337, 8u32, l336)?;
    vm.set_mapped_i32(g_map, 122usize, l337)?;
    l338 = 1114677i64;
    l339 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l340 = s_i32_0;
    ops::i64_store(vm, 0, l340, 0u32, l338)?;
    ops::i64_store(vm, 0, l340, 8u32, l339)?;
    vm.set_mapped_i32(g_map, 123usize, l340)?;
    l341 = 1114678i64;
    l342 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l343 = s_i32_0;
    ops::i64_store(vm, 0, l343, 0u32, l341)?;
    ops::i64_store(vm, 0, l343, 8u32, l342)?;
    vm.set_mapped_i32(g_map, 124usize, l343)?;
    l344 = 1114679i64;
    l345 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l346 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l346, 0u32, l344)?;
    ops::i64_store(vm, 0, l346, 8u32, l345)?;
    vm.set_mapped_i32(g_map, 125usize, l346)?;
    l347 = 1114680i64;
    l348 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l349 = s_i32_0;
    ops::i64_store(vm, 0, l349, 0u32, l347)?;
    ops::i64_store(vm, 0, l349, 8u32, l348)?;
    vm.set_mapped_i32(g_map, 126usize, l349)?;
    l350 = 1114681i64;
    l351 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l352 = s_i32_0;
    ops::i64_store(vm, 0, l352, 0u32, l350)?;
    ops::i64_store(vm, 0, l352, 8u32, l351)?;
    vm.set_mapped_i32(g_map, 127usize, l352)?;
    l353 = 1114682i64;
    l354 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l355 = s_i32_0;
    ops::i64_store(vm, 0, l355, 0u32, l353)?;
    ops::i64_store(vm, 0, l355, 8u32, l354)?;
    vm.set_mapped_i32(g_map, 128usize, l355)?;
    l356 = 1114683i64;
    l357 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l358 = s_i32_0;
    ops::i64_store(vm, 0, l358, 0u32, l356)?;
    ops::i64_store(vm, 0, l358, 8u32, l357)?;
    vm.set_mapped_i32(g_map, 129usize, l358)?;
    l359 = 1114684i64;
    l360 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l361 = s_i32_0;
    ops::i64_store(vm, 0, l361, 0u32, l359)?;
    ops::i64_store(vm, 0, l361, 8u32, l360)?;
    vm.set_mapped_i32(g_map, 130usize, l361)?;
    l362 = 1114685i64;
    l363 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l364 = s_i32_0;
    ops::i64_store(vm, 0, l364, 0u32, l362)?;
    ops::i64_store(vm, 0, l364, 8u32, l363)?;
    vm.set_mapped_i32(g_map, 131usize, l364)?;
    l365 = 1114686i64;
    l366 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l367 = s_i32_0;
    ops::i64_store(vm, 0, l367, 0u32, l365)?;
    ops::i64_store(vm, 0, l367, 8u32, l366)?;
    vm.set_mapped_i32(g_map, 132usize, l367)?;
    l368 = 1114687i64;
    l369 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l370 = s_i32_0;
    ops::i64_store(vm, 0, l370, 0u32, l368)?;
    ops::i64_store(vm, 0, l370, 8u32, l369)?;
    vm.set_mapped_i32(g_map, 133usize, l370)?;
    l371 = 1114688i64;
    l372 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l373 = s_i32_0;
    ops::i64_store(vm, 0, l373, 0u32, l371)?;
    ops::i64_store(vm, 0, l373, 8u32, l372)?;
    vm.set_mapped_i32(g_map, 134usize, l373)?;
    l374 = 1114689i64;
    l375 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l376 = s_i32_0;
    ops::i64_store(vm, 0, l376, 0u32, l374)?;
    ops::i64_store(vm, 0, l376, 8u32, l375)?;
    vm.set_mapped_i32(g_map, 135usize, l376)?;
    l377 = 1114690i64;
    l378 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l379 = s_i32_0;
    ops::i64_store(vm, 0, l379, 0u32, l377)?;
    ops::i64_store(vm, 0, l379, 8u32, l378)?;
    vm.set_mapped_i32(g_map, 136usize, l379)?;
    l380 = 1114691i64;
    l381 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l382 = s_i32_0;
    ops::i64_store(vm, 0, l382, 0u32, l380)?;
    ops::i64_store(vm, 0, l382, 8u32, l381)?;
    vm.set_mapped_i32(g_map, 137usize, l382)?;
    l383 = 1114692i64;
    l384 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l385 = s_i32_0;
    ops::i64_store(vm, 0, l385, 0u32, l383)?;
    ops::i64_store(vm, 0, l385, 8u32, l384)?;
    vm.set_mapped_i32(g_map, 138usize, l385)?;
    l386 = 1114693i64;
    l387 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l388 = s_i32_0;
    ops::i64_store(vm, 0, l388, 0u32, l386)?;
    ops::i64_store(vm, 0, l388, 8u32, l387)?;
    vm.set_mapped_i32(g_map, 139usize, l388)?;
    l389 = 1114694i64;
    l390 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l391 = s_i32_0;
    ops::i64_store(vm, 0, l391, 0u32, l389)?;
    ops::i64_store(vm, 0, l391, 8u32, l390)?;
    vm.set_mapped_i32(g_map, 140usize, l391)?;
    l392 = 1114695i64;
    l393 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l394 = s_i32_0;
    ops::i64_store(vm, 0, l394, 0u32, l392)?;
    ops::i64_store(vm, 0, l394, 8u32, l393)?;
    vm.set_mapped_i32(g_map, 141usize, l394)?;
    l395 = 1114696i64;
    l396 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l397 = s_i32_0;
    ops::i64_store(vm, 0, l397, 0u32, l395)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l397, 8u32, l396)?;
    vm.set_mapped_i32(g_map, 142usize, l397)?;
    l398 = 1114697i64;
    l399 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l400 = s_i32_0;
    ops::i64_store(vm, 0, l400, 0u32, l398)?;
    ops::i64_store(vm, 0, l400, 8u32, l399)?;
    vm.set_mapped_i32(g_map, 143usize, l400)?;
    l401 = 1114698i64;
    l402 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l403 = s_i32_0;
    ops::i64_store(vm, 0, l403, 0u32, l401)?;
    ops::i64_store(vm, 0, l403, 8u32, l402)?;
    vm.set_mapped_i32(g_map, 144usize, l403)?;
    l404 = 1114699i64;
    l405 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l406 = s_i32_0;
    ops::i64_store(vm, 0, l406, 0u32, l404)?;
    ops::i64_store(vm, 0, l406, 8u32, l405)?;
    vm.set_mapped_i32(g_map, 145usize, l406)?;
    l407 = 1114700i64;
    l408 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l409 = s_i32_0;
    ops::i64_store(vm, 0, l409, 0u32, l407)?;
    ops::i64_store(vm, 0, l409, 8u32, l408)?;
    vm.set_mapped_i32(g_map, 146usize, l409)?;
    l410 = 1114701i64;
    l411 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l412 = s_i32_0;
    ops::i64_store(vm, 0, l412, 0u32, l410)?;
    ops::i64_store(vm, 0, l412, 8u32, l411)?;
    vm.set_mapped_i32(g_map, 147usize, l412)?;
    l413 = 1114702i64;
    l414 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l415 = s_i32_0;
    ops::i64_store(vm, 0, l415, 0u32, l413)?;
    ops::i64_store(vm, 0, l415, 8u32, l414)?;
    vm.set_mapped_i32(g_map, 148usize, l415)?;
    l416 = 1114703i64;
    l417 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l418 = s_i32_0;
    ops::i64_store(vm, 0, l418, 0u32, l416)?;
    ops::i64_store(vm, 0, l418, 8u32, l417)?;
    vm.set_mapped_i32(g_map, 149usize, l418)?;
    l419 = 1114704i64;
    l420 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l421 = s_i32_0;
    ops::i64_store(vm, 0, l421, 0u32, l419)?;
    ops::i64_store(vm, 0, l421, 8u32, l420)?;
    vm.set_mapped_i32(g_map, 150usize, l421)?;
    l422 = 1114705i64;
    l423 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l424 = s_i32_0;
    ops::i64_store(vm, 0, l424, 0u32, l422)?;
    ops::i64_store(vm, 0, l424, 8u32, l423)?;
    vm.set_mapped_i32(g_map, 151usize, l424)?;
    l425 = 1114706i64;
    l426 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l427 = s_i32_0;
    ops::i64_store(vm, 0, l427, 0u32, l425)?;
    ops::i64_store(vm, 0, l427, 8u32, l426)?;
    vm.set_mapped_i32(g_map, 152usize, l427)?;
    l428 = 1114707i64;
    l429 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l430 = s_i32_0;
    ops::i64_store(vm, 0, l430, 0u32, l428)?;
    ops::i64_store(vm, 0, l430, 8u32, l429)?;
    vm.set_mapped_i32(g_map, 153usize, l430)?;
    l431 = 1114708i64;
    l432 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l433 = s_i32_0;
    ops::i64_store(vm, 0, l433, 0u32, l431)?;
    ops::i64_store(vm, 0, l433, 8u32, l432)?;
    vm.set_mapped_i32(g_map, 154usize, l433)?;
    l434 = 1114709i64;
    l435 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l436 = s_i32_0;
    ops::i64_store(vm, 0, l436, 0u32, l434)?;
    ops::i64_store(vm, 0, l436, 8u32, l435)?;
    vm.set_mapped_i32(g_map, 155usize, l436)?;
    l437 = 1114710i64;
    l438 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l439 = s_i32_0;
    ops::i64_store(vm, 0, l439, 0u32, l437)?;
    ops::i64_store(vm, 0, l439, 8u32, l438)?;
    vm.set_mapped_i32(g_map, 156usize, l439)?;
    l440 = 1114711i64;
    l441 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l442 = s_i32_0;
    ops::i64_store(vm, 0, l442, 0u32, l440)?;
    ops::i64_store(vm, 0, l442, 8u32, l441)?;
    vm.set_mapped_i32(g_map, 157usize, l442)?;
    l443 = 1114712i64;
    l444 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l445 = s_i32_0;
    ops::i64_store(vm, 0, l445, 0u32, l443)?;
    ops::i64_store(vm, 0, l445, 8u32, l444)?;
    vm.set_mapped_i32(g_map, 158usize, l445)?;
    l446 = 1114713i64;
    l447 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l448 = s_i32_0;
    ops::i64_store(vm, 0, l448, 0u32, l446)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l448, 8u32, l447)?;
    vm.set_mapped_i32(g_map, 159usize, l448)?;
    l449 = 1114714i64;
    l450 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l451 = s_i32_0;
    ops::i64_store(vm, 0, l451, 0u32, l449)?;
    ops::i64_store(vm, 0, l451, 8u32, l450)?;
    vm.set_mapped_i32(g_map, 160usize, l451)?;
    l452 = 1114715i64;
    l453 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l454 = s_i32_0;
    ops::i64_store(vm, 0, l454, 0u32, l452)?;
    ops::i64_store(vm, 0, l454, 8u32, l453)?;
    vm.set_mapped_i32(g_map, 161usize, l454)?;
    l455 = 1114716i64;
    l456 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l457 = s_i32_0;
    ops::i64_store(vm, 0, l457, 0u32, l455)?;
    ops::i64_store(vm, 0, l457, 8u32, l456)?;
    vm.set_mapped_i32(g_map, 162usize, l457)?;
    l458 = 1114717i64;
    l459 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l460 = s_i32_0;
    ops::i64_store(vm, 0, l460, 0u32, l458)?;
    ops::i64_store(vm, 0, l460, 8u32, l459)?;
    vm.set_mapped_i32(g_map, 163usize, l460)?;
    l461 = 1114718i64;
    l462 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l463 = s_i32_0;
    ops::i64_store(vm, 0, l463, 0u32, l461)?;
    ops::i64_store(vm, 0, l463, 8u32, l462)?;
    vm.set_mapped_i32(g_map, 164usize, l463)?;
    l464 = 1114719i64;
    l465 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l466 = s_i32_0;
    ops::i64_store(vm, 0, l466, 0u32, l464)?;
    ops::i64_store(vm, 0, l466, 8u32, l465)?;
    vm.set_mapped_i32(g_map, 165usize, l466)?;
    l467 = 1114720i64;
    l468 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l469 = s_i32_0;
    ops::i64_store(vm, 0, l469, 0u32, l467)?;
    ops::i64_store(vm, 0, l469, 8u32, l468)?;
    vm.set_mapped_i32(g_map, 166usize, l469)?;
    l470 = 1114721i64;
    l471 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l472 = s_i32_0;
    ops::i64_store(vm, 0, l472, 0u32, l470)?;
    ops::i64_store(vm, 0, l472, 8u32, l471)?;
    vm.set_mapped_i32(g_map, 167usize, l472)?;
    l473 = 1114722i64;
    l474 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l475 = s_i32_0;
    ops::i64_store(vm, 0, l475, 0u32, l473)?;
    ops::i64_store(vm, 0, l475, 8u32, l474)?;
    vm.set_mapped_i32(g_map, 168usize, l475)?;
    l476 = 1114723i64;
    l477 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l478 = s_i32_0;
    ops::i64_store(vm, 0, l478, 0u32, l476)?;
    ops::i64_store(vm, 0, l478, 8u32, l477)?;
    vm.set_mapped_i32(g_map, 169usize, l478)?;
    l479 = 1114724i64;
    l480 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l481 = s_i32_0;
    ops::i64_store(vm, 0, l481, 0u32, l479)?;
    ops::i64_store(vm, 0, l481, 8u32, l480)?;
    vm.set_mapped_i32(g_map, 170usize, l481)?;
    l482 = 1114725i64;
    l483 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l484 = s_i32_0;
    ops::i64_store(vm, 0, l484, 0u32, l482)?;
    ops::i64_store(vm, 0, l484, 8u32, l483)?;
    vm.set_mapped_i32(g_map, 171usize, l484)?;
    l485 = 1114726i64;
    l486 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l487 = s_i32_0;
    ops::i64_store(vm, 0, l487, 0u32, l485)?;
    ops::i64_store(vm, 0, l487, 8u32, l486)?;
    vm.set_mapped_i32(g_map, 172usize, l487)?;
    l488 = 1114727i64;
    l489 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l490 = s_i32_0;
    ops::i64_store(vm, 0, l490, 0u32, l488)?;
    ops::i64_store(vm, 0, l490, 8u32, l489)?;
    vm.set_mapped_i32(g_map, 173usize, l490)?;
    l491 = 1114728i64;
    l492 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l493 = s_i32_0;
    ops::i64_store(vm, 0, l493, 0u32, l491)?;
    ops::i64_store(vm, 0, l493, 8u32, l492)?;
    vm.set_mapped_i32(g_map, 174usize, l493)?;
    l494 = 1114729i64;
    l495 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l496 = s_i32_0;
    ops::i64_store(vm, 0, l496, 0u32, l494)?;
    ops::i64_store(vm, 0, l496, 8u32, l495)?;
    vm.set_mapped_i32(g_map, 175usize, l496)?;
    l497 = 1114730i64;
    l498 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l499 = s_i32_0;
    ops::i64_store(vm, 0, l499, 0u32, l497)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l499, 8u32, l498)?;
    vm.set_mapped_i32(g_map, 176usize, l499)?;
    l500 = 1114731i64;
    l501 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l502 = s_i32_0;
    ops::i64_store(vm, 0, l502, 0u32, l500)?;
    ops::i64_store(vm, 0, l502, 8u32, l501)?;
    vm.set_mapped_i32(g_map, 177usize, l502)?;
    l503 = 1114732i64;
    l504 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l505 = s_i32_0;
    ops::i64_store(vm, 0, l505, 0u32, l503)?;
    ops::i64_store(vm, 0, l505, 8u32, l504)?;
    vm.set_mapped_i32(g_map, 178usize, l505)?;
    l506 = 1114733i64;
    l507 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l508 = s_i32_0;
    ops::i64_store(vm, 0, l508, 0u32, l506)?;
    ops::i64_store(vm, 0, l508, 8u32, l507)?;
    vm.set_mapped_i32(g_map, 179usize, l508)?;
    l509 = 1114734i64;
    l510 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l511 = s_i32_0;
    ops::i64_store(vm, 0, l511, 0u32, l509)?;
    ops::i64_store(vm, 0, l511, 8u32, l510)?;
    vm.set_mapped_i32(g_map, 180usize, l511)?;
    l512 = 1114735i64;
    l513 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l514 = s_i32_0;
    ops::i64_store(vm, 0, l514, 0u32, l512)?;
    ops::i64_store(vm, 0, l514, 8u32, l513)?;
    vm.set_mapped_i32(g_map, 181usize, l514)?;
    l515 = 1114736i64;
    l516 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l517 = s_i32_0;
    ops::i64_store(vm, 0, l517, 0u32, l515)?;
    ops::i64_store(vm, 0, l517, 8u32, l516)?;
    vm.set_mapped_i32(g_map, 182usize, l517)?;
    l518 = 1114737i64;
    l519 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l520 = s_i32_0;
    ops::i64_store(vm, 0, l520, 0u32, l518)?;
    ops::i64_store(vm, 0, l520, 8u32, l519)?;
    vm.set_mapped_i32(g_map, 183usize, l520)?;
    l521 = 1114738i64;
    l522 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l523 = s_i32_0;
    ops::i64_store(vm, 0, l523, 0u32, l521)?;
    ops::i64_store(vm, 0, l523, 8u32, l522)?;
    vm.set_mapped_i32(g_map, 184usize, l523)?;
    l524 = 1114739i64;
    l525 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l526 = s_i32_0;
    ops::i64_store(vm, 0, l526, 0u32, l524)?;
    ops::i64_store(vm, 0, l526, 8u32, l525)?;
    vm.set_mapped_i32(g_map, 185usize, l526)?;
    l527 = 1114740i64;
    l528 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l529 = s_i32_0;
    ops::i64_store(vm, 0, l529, 0u32, l527)?;
    ops::i64_store(vm, 0, l529, 8u32, l528)?;
    vm.set_mapped_i32(g_map, 186usize, l529)?;
    l530 = 1114741i64;
    l531 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l532 = s_i32_0;
    ops::i64_store(vm, 0, l532, 0u32, l530)?;
    ops::i64_store(vm, 0, l532, 8u32, l531)?;
    vm.set_mapped_i32(g_map, 187usize, l532)?;
    l533 = 1114742i64;
    l534 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l535 = s_i32_0;
    ops::i64_store(vm, 0, l535, 0u32, l533)?;
    ops::i64_store(vm, 0, l535, 8u32, l534)?;
    vm.set_mapped_i32(g_map, 188usize, l535)?;
    l536 = 1114743i64;
    l537 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l538 = s_i32_0;
    ops::i64_store(vm, 0, l538, 0u32, l536)?;
    ops::i64_store(vm, 0, l538, 8u32, l537)?;
    vm.set_mapped_i32(g_map, 189usize, l538)?;
    l539 = 1114744i64;
    l540 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l541 = s_i32_0;
    ops::i64_store(vm, 0, l541, 0u32, l539)?;
    ops::i64_store(vm, 0, l541, 8u32, l540)?;
    vm.set_mapped_i32(g_map, 190usize, l541)?;
    l542 = 1114745i64;
    l543 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l544 = s_i32_0;
    ops::i64_store(vm, 0, l544, 0u32, l542)?;
    ops::i64_store(vm, 0, l544, 8u32, l543)?;
    vm.set_mapped_i32(g_map, 191usize, l544)?;
    l545 = 1114746i64;
    l546 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l547 = s_i32_0;
    ops::i64_store(vm, 0, l547, 0u32, l545)?;
    ops::i64_store(vm, 0, l547, 8u32, l546)?;
    vm.set_mapped_i32(g_map, 192usize, l547)?;
    l548 = 1114747i64;
    l549 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l550 = s_i32_0;
    ops::i64_store(vm, 0, l550, 0u32, l548)?;
    ops::i64_store(vm, 0, l550, 8u32, l549)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 193usize, l550)?;
    l551 = 1114748i64;
    l552 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l553 = s_i32_0;
    ops::i64_store(vm, 0, l553, 0u32, l551)?;
    ops::i64_store(vm, 0, l553, 8u32, l552)?;
    vm.set_mapped_i32(g_map, 194usize, l553)?;
    l554 = 1114749i64;
    l555 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l556 = s_i32_0;
    ops::i64_store(vm, 0, l556, 0u32, l554)?;
    ops::i64_store(vm, 0, l556, 8u32, l555)?;
    vm.set_mapped_i32(g_map, 195usize, l556)?;
    l557 = 1114750i64;
    l558 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l559 = s_i32_0;
    ops::i64_store(vm, 0, l559, 0u32, l557)?;
    ops::i64_store(vm, 0, l559, 8u32, l558)?;
    vm.set_mapped_i32(g_map, 196usize, l559)?;
    l560 = 1114751i64;
    l561 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l562 = s_i32_0;
    ops::i64_store(vm, 0, l562, 0u32, l560)?;
    ops::i64_store(vm, 0, l562, 8u32, l561)?;
    vm.set_mapped_i32(g_map, 197usize, l562)?;
    l563 = 1114752i64;
    l564 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l565 = s_i32_0;
    ops::i64_store(vm, 0, l565, 0u32, l563)?;
    ops::i64_store(vm, 0, l565, 8u32, l564)?;
    vm.set_mapped_i32(g_map, 198usize, l565)?;
    l566 = 1114753i64;
    l567 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l568 = s_i32_0;
    ops::i64_store(vm, 0, l568, 0u32, l566)?;
    ops::i64_store(vm, 0, l568, 8u32, l567)?;
    vm.set_mapped_i32(g_map, 199usize, l568)?;
    l569 = 1114754i64;
    l570 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l571 = s_i32_0;
    ops::i64_store(vm, 0, l571, 0u32, l569)?;
    ops::i64_store(vm, 0, l571, 8u32, l570)?;
    vm.set_mapped_i32(g_map, 200usize, l571)?;
    l572 = 1114755i64;
    l573 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l574 = s_i32_0;
    ops::i64_store(vm, 0, l574, 0u32, l572)?;
    ops::i64_store(vm, 0, l574, 8u32, l573)?;
    vm.set_mapped_i32(g_map, 201usize, l574)?;
    l575 = 1114756i64;
    l576 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l577 = s_i32_0;
    ops::i64_store(vm, 0, l577, 0u32, l575)?;
    ops::i64_store(vm, 0, l577, 8u32, l576)?;
    vm.set_mapped_i32(g_map, 202usize, l577)?;
    l578 = 1114757i64;
    l579 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l580 = s_i32_0;
    ops::i64_store(vm, 0, l580, 0u32, l578)?;
    ops::i64_store(vm, 0, l580, 8u32, l579)?;
    vm.set_mapped_i32(g_map, 203usize, l580)?;
    l581 = 1114758i64;
    l582 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l583 = s_i32_0;
    ops::i64_store(vm, 0, l583, 0u32, l581)?;
    ops::i64_store(vm, 0, l583, 8u32, l582)?;
    vm.set_mapped_i32(g_map, 204usize, l583)?;
    l584 = 1114759i64;
    l585 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l586 = s_i32_0;
    ops::i64_store(vm, 0, l586, 0u32, l584)?;
    ops::i64_store(vm, 0, l586, 8u32, l585)?;
    vm.set_mapped_i32(g_map, 205usize, l586)?;
    l587 = 1115015i64;
    l588 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l589 = s_i32_0;
    ops::i64_store(vm, 0, l589, 0u32, l587)?;
    ops::i64_store(vm, 0, l589, 8u32, l588)?;
    vm.set_mapped_i32(g_map, 206usize, l589)?;
    l590 = 1115271i64;
    l591 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l592 = s_i32_0;
    ops::i64_store(vm, 0, l592, 0u32, l590)?;
    ops::i64_store(vm, 0, l592, 8u32, l591)?;
    vm.set_mapped_i32(g_map, 207usize, l592)?;
    l593 = 1115527i64;
    l594 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l595 = s_i32_0;
    ops::i64_store(vm, 0, l595, 0u32, l593)?;
    ops::i64_store(vm, 0, l595, 8u32, l594)?;
    vm.set_mapped_i32(g_map, 208usize, l595)?;
    l596 = 1115783i64;
    l597 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l598 = s_i32_0;
    ops::i64_store(vm, 0, l598, 0u32, l596)?;
    ops::i64_store(vm, 0, l598, 8u32, l597)?;
    vm.set_mapped_i32(g_map, 209usize, l598)?;
    l599 = 1116039i64;
    l600 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l601 = s_i32_0;
    ops::i64_store(vm, 0, l601, 0u32, l599)?;
    ops::i64_store(vm, 0, l601, 8u32, l600)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 210usize, l601)?;
    l602 = 1116040i64;
    l603 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l604 = s_i32_0;
    ops::i64_store(vm, 0, l604, 0u32, l602)?;
    ops::i64_store(vm, 0, l604, 8u32, l603)?;
    vm.set_mapped_i32(g_map, 211usize, l604)?;
    l605 = 1116048i64;
    l606 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l607 = s_i32_0;
    ops::i64_store(vm, 0, l607, 0u32, l605)?;
    ops::i64_store(vm, 0, l607, 8u32, l606)?;
    vm.set_mapped_i32(g_map, 212usize, l607)?;
    l608 = 1116049i64;
    l609 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l610 = s_i32_0;
    ops::i64_store(vm, 0, l610, 0u32, l608)?;
    ops::i64_store(vm, 0, l610, 8u32, l609)?;
    vm.set_mapped_i32(g_map, 213usize, l610)?;
    l611 = 1116050i64;
    l612 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l613 = s_i32_0;
    ops::i64_store(vm, 0, l613, 0u32, l611)?;
    ops::i64_store(vm, 0, l613, 8u32, l612)?;
    vm.set_mapped_i32(g_map, 214usize, l613)?;
    l614 = 1116051i64;
    l615 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l616 = s_i32_0;
    ops::i64_store(vm, 0, l616, 0u32, l614)?;
    ops::i64_store(vm, 0, l616, 8u32, l615)?;
    vm.set_mapped_i32(g_map, 215usize, l616)?;
    l617 = 1116052i64;
    l618 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l619 = s_i32_0;
    ops::i64_store(vm, 0, l619, 0u32, l617)?;
    ops::i64_store(vm, 0, l619, 8u32, l618)?;
    vm.set_mapped_i32(g_map, 216usize, l619)?;
    l620 = 1116053i64;
    l621 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l622 = s_i32_0;
    ops::i64_store(vm, 0, l622, 0u32, l620)?;
    ops::i64_store(vm, 0, l622, 8u32, l621)?;
    vm.set_mapped_i32(g_map, 217usize, l622)?;
    l623 = 1116054i64;
    l624 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l625 = s_i32_0;
    ops::i64_store(vm, 0, l625, 0u32, l623)?;
    ops::i64_store(vm, 0, l625, 8u32, l624)?;
    vm.set_mapped_i32(g_map, 218usize, l625)?;
    l626 = 1116304i64;
    l627 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l628 = s_i32_0;
    ops::i64_store(vm, 0, l628, 0u32, l626)?;
    ops::i64_store(vm, 0, l628, 8u32, l627)?;
    vm.set_mapped_i32(g_map, 219usize, l628)?;
    l629 = 1116305i64;
    l630 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l631 = s_i32_0;
    ops::i64_store(vm, 0, l631, 0u32, l629)?;
    ops::i64_store(vm, 0, l631, 8u32, l630)?;
    vm.set_mapped_i32(g_map, 220usize, l631)?;
    l632 = 1116306i64;
    l633 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l634 = s_i32_0;
    ops::i64_store(vm, 0, l634, 0u32, l632)?;
    ops::i64_store(vm, 0, l634, 8u32, l633)?;
    vm.set_mapped_i32(g_map, 221usize, l634)?;
    l635 = 1116307i64;
    l636 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l637 = s_i32_0;
    ops::i64_store(vm, 0, l637, 0u32, l635)?;
    ops::i64_store(vm, 0, l637, 8u32, l636)?;
    vm.set_mapped_i32(g_map, 222usize, l637)?;
    l638 = 1116308i64;
    l639 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l640 = s_i32_0;
    ops::i64_store(vm, 0, l640, 0u32, l638)?;
    ops::i64_store(vm, 0, l640, 8u32, l639)?;
    vm.set_mapped_i32(g_map, 223usize, l640)?;
    l641 = 1116309i64;
    l642 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l643 = s_i32_0;
    ops::i64_store(vm, 0, l643, 0u32, l641)?;
    ops::i64_store(vm, 0, l643, 8u32, l642)?;
    vm.set_mapped_i32(g_map, 224usize, l643)?;
    l644 = 1116310i64;
    l645 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l646 = s_i32_0;
    ops::i64_store(vm, 0, l646, 0u32, l644)?;
    ops::i64_store(vm, 0, l646, 8u32, l645)?;
    vm.set_mapped_i32(g_map, 225usize, l646)?;
    l647 = 1116311i64;
    l648 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l649 = s_i32_0;
    ops::i64_store(vm, 0, l649, 0u32, l647)?;
    ops::i64_store(vm, 0, l649, 8u32, l648)?;
    vm.set_mapped_i32(g_map, 226usize, l649)?;
    l650 = 1116312i64;
    l651 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l652 = s_i32_0;
    ops::i64_store(vm, 0, l652, 0u32, l650)?;
    ops::i64_store(vm, 0, l652, 8u32, l651)?;
    vm.set_mapped_i32(g_map, 227usize, l652)?;
    vm.deduct_1(host)?;
    l653 = 1116313i64;
    l654 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l655 = s_i32_0;
    ops::i64_store(vm, 0, l655, 0u32, l653)?;
    ops::i64_store(vm, 0, l655, 8u32, l654)?;
    vm.set_mapped_i32(g_map, 228usize, l655)?;
    l656 = 1116314i64;
    l657 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l658 = s_i32_0;
    ops::i64_store(vm, 0, l658, 0u32, l656)?;
    ops::i64_store(vm, 0, l658, 8u32, l657)?;
    vm.set_mapped_i32(g_map, 229usize, l658)?;
    l659 = 1116315i64;
    l660 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l661 = s_i32_0;
    ops::i64_store(vm, 0, l661, 0u32, l659)?;
    ops::i64_store(vm, 0, l661, 8u32, l660)?;
    vm.set_mapped_i32(g_map, 230usize, l661)?;
    l662 = 1116316i64;
    l663 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l664 = s_i32_0;
    ops::i64_store(vm, 0, l664, 0u32, l662)?;
    ops::i64_store(vm, 0, l664, 8u32, l663)?;
    vm.set_mapped_i32(g_map, 231usize, l664)?;
    l665 = 1116317i64;
    l666 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l667 = s_i32_0;
    ops::i64_store(vm, 0, l667, 0u32, l665)?;
    ops::i64_store(vm, 0, l667, 8u32, l666)?;
    vm.set_mapped_i32(g_map, 232usize, l667)?;
    l668 = 1116318i64;
    l669 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l670 = s_i32_0;
    ops::i64_store(vm, 0, l670, 0u32, l668)?;
    ops::i64_store(vm, 0, l670, 8u32, l669)?;
    vm.set_mapped_i32(g_map, 233usize, l670)?;
    l671 = 1116319i64;
    l672 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l673 = s_i32_0;
    ops::i64_store(vm, 0, l673, 0u32, l671)?;
    ops::i64_store(vm, 0, l673, 8u32, l672)?;
    vm.set_mapped_i32(g_map, 234usize, l673)?;
    l674 = 1116320i64;
    l675 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l676 = s_i32_0;
    ops::i64_store(vm, 0, l676, 0u32, l674)?;
    ops::i64_store(vm, 0, l676, 8u32, l675)?;
    vm.set_mapped_i32(g_map, 235usize, l676)?;
    l677 = 1116321i64;
    l678 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l679 = s_i32_0;
    ops::i64_store(vm, 0, l679, 0u32, l677)?;
    ops::i64_store(vm, 0, l679, 8u32, l678)?;
    vm.set_mapped_i32(g_map, 236usize, l679)?;
    l680 = 1116322i64;
    l681 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l682 = s_i32_0;
    ops::i64_store(vm, 0, l682, 0u32, l680)?;
    ops::i64_store(vm, 0, l682, 8u32, l681)?;
    vm.set_mapped_i32(g_map, 237usize, l682)?;
    l683 = 1116323i64;
    l684 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l685 = s_i32_0;
    ops::i64_store(vm, 0, l685, 0u32, l683)?;
    ops::i64_store(vm, 0, l685, 8u32, l684)?;
    vm.set_mapped_i32(g_map, 238usize, l685)?;
    l686 = 1116324i64;
    l687 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l688 = s_i32_0;
    ops::i64_store(vm, 0, l688, 0u32, l686)?;
    ops::i64_store(vm, 0, l688, 8u32, l687)?;
    vm.set_mapped_i32(g_map, 239usize, l688)?;
    l689 = 1116325i64;
    l690 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l691 = s_i32_0;
    ops::i64_store(vm, 0, l691, 0u32, l689)?;
    ops::i64_store(vm, 0, l691, 8u32, l690)?;
    vm.set_mapped_i32(g_map, 240usize, l691)?;
    l692 = 1116326i64;
    l693 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l694 = s_i32_0;
    ops::i64_store(vm, 0, l694, 0u32, l692)?;
    ops::i64_store(vm, 0, l694, 8u32, l693)?;
    vm.set_mapped_i32(g_map, 241usize, l694)?;
    l695 = 1116327i64;
    l696 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l697 = s_i32_0;
    ops::i64_store(vm, 0, l697, 0u32, l695)?;
    ops::i64_store(vm, 0, l697, 8u32, l696)?;
    vm.set_mapped_i32(g_map, 242usize, l697)?;
    l698 = 1116328i64;
    l699 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l700 = s_i32_0;
    ops::i64_store(vm, 0, l700, 0u32, l698)?;
    ops::i64_store(vm, 0, l700, 8u32, l699)?;
    vm.set_mapped_i32(g_map, 243usize, l700)?;
    l701 = 1116329i64;
    l702 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l703 = s_i32_0;
    ops::i64_store(vm, 0, l703, 0u32, l701)?;
    ops::i64_store(vm, 0, l703, 8u32, l702)?;
    vm.set_mapped_i32(g_map, 244usize, l703)?;
    vm.deduct_1(host)?;
    l704 = 1116330i64;
    l705 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l706 = s_i32_0;
    ops::i64_store(vm, 0, l706, 0u32, l704)?;
    ops::i64_store(vm, 0, l706, 8u32, l705)?;
    vm.set_mapped_i32(g_map, 245usize, l706)?;
    l707 = 1116331i64;
    l708 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l709 = s_i32_0;
    ops::i64_store(vm, 0, l709, 0u32, l707)?;
    ops::i64_store(vm, 0, l709, 8u32, l708)?;
    vm.set_mapped_i32(g_map, 246usize, l709)?;
    l710 = 1116332i64;
    l711 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l712 = s_i32_0;
    ops::i64_store(vm, 0, l712, 0u32, l710)?;
    ops::i64_store(vm, 0, l712, 8u32, l711)?;
    vm.set_mapped_i32(g_map, 247usize, l712)?;
    l713 = 1116333i64;
    l714 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l715 = s_i32_0;
    ops::i64_store(vm, 0, l715, 0u32, l713)?;
    ops::i64_store(vm, 0, l715, 8u32, l714)?;
    vm.set_mapped_i32(g_map, 248usize, l715)?;
    l716 = 1116334i64;
    l717 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l718 = s_i32_0;
    ops::i64_store(vm, 0, l718, 0u32, l716)?;
    ops::i64_store(vm, 0, l718, 8u32, l717)?;
    vm.set_mapped_i32(g_map, 249usize, l718)?;
    l719 = 1116335i64;
    l720 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l721 = s_i32_0;
    ops::i64_store(vm, 0, l721, 0u32, l719)?;
    ops::i64_store(vm, 0, l721, 8u32, l720)?;
    vm.set_mapped_i32(g_map, 250usize, l721)?;
    l722 = 1116336i64;
    l723 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l724 = s_i32_0;
    ops::i64_store(vm, 0, l724, 0u32, l722)?;
    ops::i64_store(vm, 0, l724, 8u32, l723)?;
    vm.set_mapped_i32(g_map, 251usize, l724)?;
    l725 = 1116337i64;
    l726 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l727 = s_i32_0;
    ops::i64_store(vm, 0, l727, 0u32, l725)?;
    ops::i64_store(vm, 0, l727, 8u32, l726)?;
    vm.set_mapped_i32(g_map, 252usize, l727)?;
    l728 = 1116338i64;
    l729 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l730 = s_i32_0;
    ops::i64_store(vm, 0, l730, 0u32, l728)?;
    ops::i64_store(vm, 0, l730, 8u32, l729)?;
    vm.set_mapped_i32(g_map, 253usize, l730)?;
    l731 = 1116339i64;
    l732 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l733 = s_i32_0;
    ops::i64_store(vm, 0, l733, 0u32, l731)?;
    ops::i64_store(vm, 0, l733, 8u32, l732)?;
    vm.set_mapped_i32(g_map, 254usize, l733)?;
    l734 = 1116340i64;
    l735 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l736 = s_i32_0;
    ops::i64_store(vm, 0, l736, 0u32, l734)?;
    ops::i64_store(vm, 0, l736, 8u32, l735)?;
    vm.set_mapped_i32(g_map, 255usize, l736)?;
    l737 = 1116341i64;
    l738 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l739 = s_i32_0;
    ops::i64_store(vm, 0, l739, 0u32, l737)?;
    ops::i64_store(vm, 0, l739, 8u32, l738)?;
    vm.set_mapped_i32(g_map, 256usize, l739)?;
    l740 = 1116342i64;
    l741 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l742 = s_i32_0;
    ops::i64_store(vm, 0, l742, 0u32, l740)?;
    ops::i64_store(vm, 0, l742, 8u32, l741)?;
    vm.set_mapped_i32(g_map, 257usize, l742)?;
    l743 = 1116343i64;
    l744 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l745 = s_i32_0;
    ops::i64_store(vm, 0, l745, 0u32, l743)?;
    ops::i64_store(vm, 0, l745, 8u32, l744)?;
    vm.set_mapped_i32(g_map, 258usize, l745)?;
    l746 = 1116344i64;
    l747 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l748 = s_i32_0;
    ops::i64_store(vm, 0, l748, 0u32, l746)?;
    ops::i64_store(vm, 0, l748, 8u32, l747)?;
    vm.set_mapped_i32(g_map, 259usize, l748)?;
    l749 = 1116345i64;
    l750 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l751 = s_i32_0;
    ops::i64_store(vm, 0, l751, 0u32, l749)?;
    ops::i64_store(vm, 0, l751, 8u32, l750)?;
    vm.set_mapped_i32(g_map, 260usize, l751)?;
    l752 = 1116346i64;
    l753 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l754 = s_i32_0;
    ops::i64_store(vm, 0, l754, 0u32, l752)?;
    ops::i64_store(vm, 0, l754, 8u32, l753)?;
    vm.set_mapped_i32(g_map, 261usize, l754)?;
    l755 = 1116347i64;
    vm.deduct_1(host)?;
    l756 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l757 = s_i32_0;
    ops::i64_store(vm, 0, l757, 0u32, l755)?;
    ops::i64_store(vm, 0, l757, 8u32, l756)?;
    vm.set_mapped_i32(g_map, 262usize, l757)?;
    l758 = 1116348i64;
    l759 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l760 = s_i32_0;
    ops::i64_store(vm, 0, l760, 0u32, l758)?;
    ops::i64_store(vm, 0, l760, 8u32, l759)?;
    vm.set_mapped_i32(g_map, 263usize, l760)?;
    l761 = 1116349i64;
    l762 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l763 = s_i32_0;
    ops::i64_store(vm, 0, l763, 0u32, l761)?;
    ops::i64_store(vm, 0, l763, 8u32, l762)?;
    vm.set_mapped_i32(g_map, 264usize, l763)?;
    l764 = 1116350i64;
    l765 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l766 = s_i32_0;
    ops::i64_store(vm, 0, l766, 0u32, l764)?;
    ops::i64_store(vm, 0, l766, 8u32, l765)?;
    vm.set_mapped_i32(g_map, 265usize, l766)?;
    l767 = 1116351i64;
    l768 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l769 = s_i32_0;
    ops::i64_store(vm, 0, l769, 0u32, l767)?;
    ops::i64_store(vm, 0, l769, 8u32, l768)?;
    vm.set_mapped_i32(g_map, 266usize, l769)?;
    l770 = 1116352i64;
    l771 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l772 = s_i32_0;
    ops::i64_store(vm, 0, l772, 0u32, l770)?;
    ops::i64_store(vm, 0, l772, 8u32, l771)?;
    vm.set_mapped_i32(g_map, 267usize, l772)?;
    l773 = 1116353i64;
    l774 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l775 = s_i32_0;
    ops::i64_store(vm, 0, l775, 0u32, l773)?;
    ops::i64_store(vm, 0, l775, 8u32, l774)?;
    vm.set_mapped_i32(g_map, 268usize, l775)?;
    l776 = 1116354i64;
    l777 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l778 = s_i32_0;
    ops::i64_store(vm, 0, l778, 0u32, l776)?;
    ops::i64_store(vm, 0, l778, 8u32, l777)?;
    vm.set_mapped_i32(g_map, 269usize, l778)?;
    l779 = 1116560i64;
    l780 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l781 = s_i32_0;
    ops::i64_store(vm, 0, l781, 0u32, l779)?;
    ops::i64_store(vm, 0, l781, 8u32, l780)?;
    vm.set_mapped_i32(g_map, 270usize, l781)?;
    l782 = 1116561i64;
    l783 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l784 = s_i32_0;
    ops::i64_store(vm, 0, l784, 0u32, l782)?;
    ops::i64_store(vm, 0, l784, 8u32, l783)?;
    vm.set_mapped_i32(g_map, 271usize, l784)?;
    l785 = 1116562i64;
    l786 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l787 = s_i32_0;
    ops::i64_store(vm, 0, l787, 0u32, l785)?;
    ops::i64_store(vm, 0, l787, 8u32, l786)?;
    vm.set_mapped_i32(g_map, 272usize, l787)?;
    l788 = 1116563i64;
    l789 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l790 = s_i32_0;
    ops::i64_store(vm, 0, l790, 0u32, l788)?;
    ops::i64_store(vm, 0, l790, 8u32, l789)?;
    vm.set_mapped_i32(g_map, 273usize, l790)?;
    l791 = 1116564i64;
    l792 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l793 = s_i32_0;
    ops::i64_store(vm, 0, l793, 0u32, l791)?;
    ops::i64_store(vm, 0, l793, 8u32, l792)?;
    vm.set_mapped_i32(g_map, 274usize, l793)?;
    l794 = 1116565i64;
    l795 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l796 = s_i32_0;
    ops::i64_store(vm, 0, l796, 0u32, l794)?;
    ops::i64_store(vm, 0, l796, 8u32, l795)?;
    vm.set_mapped_i32(g_map, 275usize, l796)?;
    l797 = 1116566i64;
    l798 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l799 = s_i32_0;
    ops::i64_store(vm, 0, l799, 0u32, l797)?;
    ops::i64_store(vm, 0, l799, 8u32, l798)?;
    vm.set_mapped_i32(g_map, 276usize, l799)?;
    l800 = 1116567i64;
    l801 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l802 = s_i32_0;
    ops::i64_store(vm, 0, l802, 0u32, l800)?;
    ops::i64_store(vm, 0, l802, 8u32, l801)?;
    vm.set_mapped_i32(g_map, 277usize, l802)?;
    l803 = 1116568i64;
    l804 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l805 = s_i32_0;
    ops::i64_store(vm, 0, l805, 0u32, l803)?;
    ops::i64_store(vm, 0, l805, 8u32, l804)?;
    vm.set_mapped_i32(g_map, 278usize, l805)?;
    l806 = 1116569i64;
    vm.deduct_1(host)?;
    l807 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l808 = s_i32_0;
    ops::i64_store(vm, 0, l808, 0u32, l806)?;
    ops::i64_store(vm, 0, l808, 8u32, l807)?;
    vm.set_mapped_i32(g_map, 279usize, l808)?;
    l809 = 1116570i64;
    l810 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l811 = s_i32_0;
    ops::i64_store(vm, 0, l811, 0u32, l809)?;
    ops::i64_store(vm, 0, l811, 8u32, l810)?;
    vm.set_mapped_i32(g_map, 280usize, l811)?;
    l812 = 1116571i64;
    l813 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l814 = s_i32_0;
    ops::i64_store(vm, 0, l814, 0u32, l812)?;
    ops::i64_store(vm, 0, l814, 8u32, l813)?;
    vm.set_mapped_i32(g_map, 281usize, l814)?;
    l815 = 1116624i64;
    l816 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l817 = s_i32_0;
    ops::i64_store(vm, 0, l817, 0u32, l815)?;
    ops::i64_store(vm, 0, l817, 8u32, l816)?;
    vm.set_mapped_i32(g_map, 282usize, l817)?;
    l818 = 1116625i64;
    l819 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l820 = s_i32_0;
    ops::i64_store(vm, 0, l820, 0u32, l818)?;
    ops::i64_store(vm, 0, l820, 8u32, l819)?;
    vm.set_mapped_i32(g_map, 283usize, l820)?;
    l821 = 1116626i64;
    l822 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l823 = s_i32_0;
    ops::i64_store(vm, 0, l823, 0u32, l821)?;
    ops::i64_store(vm, 0, l823, 8u32, l822)?;
    vm.set_mapped_i32(g_map, 284usize, l823)?;
    l824 = 1116627i64;
    l825 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l826 = s_i32_0;
    ops::i64_store(vm, 0, l826, 0u32, l824)?;
    ops::i64_store(vm, 0, l826, 8u32, l825)?;
    vm.set_mapped_i32(g_map, 285usize, l826)?;
    l827 = 1116628i64;
    l828 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l829 = s_i32_0;
    ops::i64_store(vm, 0, l829, 0u32, l827)?;
    ops::i64_store(vm, 0, l829, 8u32, l828)?;
    vm.set_mapped_i32(g_map, 286usize, l829)?;
    l830 = 1116629i64;
    l831 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l832 = s_i32_0;
    ops::i64_store(vm, 0, l832, 0u32, l830)?;
    ops::i64_store(vm, 0, l832, 8u32, l831)?;
    vm.set_mapped_i32(g_map, 287usize, l832)?;
    l833 = 1116630i64;
    l834 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l835 = s_i32_0;
    ops::i64_store(vm, 0, l835, 0u32, l833)?;
    ops::i64_store(vm, 0, l835, 8u32, l834)?;
    vm.set_mapped_i32(g_map, 288usize, l835)?;
    l836 = 1116631i64;
    l837 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l838 = s_i32_0;
    ops::i64_store(vm, 0, l838, 0u32, l836)?;
    ops::i64_store(vm, 0, l838, 8u32, l837)?;
    vm.set_mapped_i32(g_map, 289usize, l838)?;
    l839 = 1116632i64;
    l840 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l841 = s_i32_0;
    ops::i64_store(vm, 0, l841, 0u32, l839)?;
    ops::i64_store(vm, 0, l841, 8u32, l840)?;
    vm.set_mapped_i32(g_map, 290usize, l841)?;
    l842 = 1116633i64;
    l843 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l844 = s_i32_0;
    ops::i64_store(vm, 0, l844, 0u32, l842)?;
    ops::i64_store(vm, 0, l844, 8u32, l843)?;
    vm.set_mapped_i32(g_map, 291usize, l844)?;
    l845 = 1116634i64;
    l846 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l847 = s_i32_0;
    ops::i64_store(vm, 0, l847, 0u32, l845)?;
    ops::i64_store(vm, 0, l847, 8u32, l846)?;
    vm.set_mapped_i32(g_map, 292usize, l847)?;
    l848 = 1116635i64;
    l849 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l850 = s_i32_0;
    ops::i64_store(vm, 0, l850, 0u32, l848)?;
    ops::i64_store(vm, 0, l850, 8u32, l849)?;
    vm.set_mapped_i32(g_map, 293usize, l850)?;
    l851 = 1116636i64;
    l852 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l853 = s_i32_0;
    ops::i64_store(vm, 0, l853, 0u32, l851)?;
    ops::i64_store(vm, 0, l853, 8u32, l852)?;
    vm.set_mapped_i32(g_map, 294usize, l853)?;
    l854 = 1116637i64;
    l855 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l856 = s_i32_0;
    ops::i64_store(vm, 0, l856, 0u32, l854)?;
    ops::i64_store(vm, 0, l856, 8u32, l855)?;
    vm.set_mapped_i32(g_map, 295usize, l856)?;
    l857 = 1116638i64;
    l858 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l859 = s_i32_0;
    ops::i64_store(vm, 0, l859, 0u32, l857)?;
    ops::i64_store(vm, 0, l859, 8u32, l858)?;
    vm.set_mapped_i32(g_map, 296usize, l859)?;
    l860 = 1116639i64;
    l861 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l862 = s_i32_0;
    ops::i64_store(vm, 0, l862, 0u32, l860)?;
    ops::i64_store(vm, 0, l862, 8u32, l861)?;
    vm.set_mapped_i32(g_map, 297usize, l862)?;
    l863 = 1116640i64;
    l864 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l865 = s_i32_0;
    ops::i64_store(vm, 0, l865, 0u32, l863)?;
    ops::i64_store(vm, 0, l865, 8u32, l864)?;
    vm.set_mapped_i32(g_map, 298usize, l865)?;
    l866 = 1116641i64;
    l867 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l868 = s_i32_0;
    ops::i64_store(vm, 0, l868, 0u32, l866)?;
    ops::i64_store(vm, 0, l868, 8u32, l867)?;
    vm.set_mapped_i32(g_map, 299usize, l868)?;
    l869 = 1116642i64;
    l870 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l871 = s_i32_0;
    ops::i64_store(vm, 0, l871, 0u32, l869)?;
    ops::i64_store(vm, 0, l871, 8u32, l870)?;
    vm.set_mapped_i32(g_map, 300usize, l871)?;
    l872 = 1116643i64;
    l873 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l874 = s_i32_0;
    ops::i64_store(vm, 0, l874, 0u32, l872)?;
    ops::i64_store(vm, 0, l874, 8u32, l873)?;
    vm.set_mapped_i32(g_map, 301usize, l874)?;
    l875 = 1116644i64;
    l876 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l877 = s_i32_0;
    ops::i64_store(vm, 0, l877, 0u32, l875)?;
    ops::i64_store(vm, 0, l877, 8u32, l876)?;
    vm.set_mapped_i32(g_map, 302usize, l877)?;
    l878 = 1116645i64;
    l879 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l880 = s_i32_0;
    ops::i64_store(vm, 0, l880, 0u32, l878)?;
    ops::i64_store(vm, 0, l880, 8u32, l879)?;
    vm.set_mapped_i32(g_map, 303usize, l880)?;
    l881 = 1116646i64;
    l882 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l883 = s_i32_0;
    ops::i64_store(vm, 0, l883, 0u32, l881)?;
    ops::i64_store(vm, 0, l883, 8u32, l882)?;
    vm.set_mapped_i32(g_map, 304usize, l883)?;
    l884 = 1116647i64;
    l885 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l886 = s_i32_0;
    ops::i64_store(vm, 0, l886, 0u32, l884)?;
    ops::i64_store(vm, 0, l886, 8u32, l885)?;
    vm.set_mapped_i32(g_map, 305usize, l886)?;
    l887 = 1116648i64;
    l888 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l889 = s_i32_0;
    ops::i64_store(vm, 0, l889, 0u32, l887)?;
    ops::i64_store(vm, 0, l889, 8u32, l888)?;
    vm.set_mapped_i32(g_map, 306usize, l889)?;
    l890 = 1116649i64;
    l891 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l892 = s_i32_0;
    ops::i64_store(vm, 0, l892, 0u32, l890)?;
    ops::i64_store(vm, 0, l892, 8u32, l891)?;
    vm.set_mapped_i32(g_map, 307usize, l892)?;
    l893 = 1116650i64;
    l894 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l895 = s_i32_0;
    ops::i64_store(vm, 0, l895, 0u32, l893)?;
    ops::i64_store(vm, 0, l895, 8u32, l894)?;
    vm.set_mapped_i32(g_map, 308usize, l895)?;
    l896 = 1116651i64;
    l897 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l898 = s_i32_0;
    ops::i64_store(vm, 0, l898, 0u32, l896)?;
    ops::i64_store(vm, 0, l898, 8u32, l897)?;
    vm.set_mapped_i32(g_map, 309usize, l898)?;
    l899 = 1116652i64;
    l900 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l901 = s_i32_0;
    ops::i64_store(vm, 0, l901, 0u32, l899)?;
    ops::i64_store(vm, 0, l901, 8u32, l900)?;
    vm.set_mapped_i32(g_map, 310usize, l901)?;
    l902 = 1116653i64;
    l903 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l904 = s_i32_0;
    ops::i64_store(vm, 0, l904, 0u32, l902)?;
    ops::i64_store(vm, 0, l904, 8u32, l903)?;
    vm.set_mapped_i32(g_map, 311usize, l904)?;
    l905 = 1116654i64;
    l906 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l907 = s_i32_0;
    ops::i64_store(vm, 0, l907, 0u32, l905)?;
    ops::i64_store(vm, 0, l907, 8u32, l906)?;
    vm.set_mapped_i32(g_map, 312usize, l907)?;
    l908 = 1116655i64;
    l909 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l910 = s_i32_0;
    ops::i64_store(vm, 0, l910, 0u32, l908)?;
    ops::i64_store(vm, 0, l910, 8u32, l909)?;
    vm.set_mapped_i32(g_map, 313usize, l910)?;
    l911 = 1116656i64;
    l912 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l913 = s_i32_0;
    ops::i64_store(vm, 0, l913, 0u32, l911)?;
    ops::i64_store(vm, 0, l913, 8u32, l912)?;
    vm.set_mapped_i32(g_map, 314usize, l913)?;
    l914 = 1116657i64;
    l915 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l916 = s_i32_0;
    ops::i64_store(vm, 0, l916, 0u32, l914)?;
    ops::i64_store(vm, 0, l916, 8u32, l915)?;
    vm.set_mapped_i32(g_map, 315usize, l916)?;
    l917 = 1116658i64;
    l918 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l919 = s_i32_0;
    ops::i64_store(vm, 0, l919, 0u32, l917)?;
    ops::i64_store(vm, 0, l919, 8u32, l918)?;
    vm.set_mapped_i32(g_map, 316usize, l919)?;
    l920 = 1116659i64;
    l921 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l922 = s_i32_0;
    ops::i64_store(vm, 0, l922, 0u32, l920)?;
    ops::i64_store(vm, 0, l922, 8u32, l921)?;
    vm.set_mapped_i32(g_map, 317usize, l922)?;
    l923 = 1116660i64;
    l924 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l925 = s_i32_0;
    ops::i64_store(vm, 0, l925, 0u32, l923)?;
    ops::i64_store(vm, 0, l925, 8u32, l924)?;
    vm.set_mapped_i32(g_map, 318usize, l925)?;
    l926 = 1116661i64;
    l927 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l928 = s_i32_0;
    ops::i64_store(vm, 0, l928, 0u32, l926)?;
    ops::i64_store(vm, 0, l928, 8u32, l927)?;
    vm.set_mapped_i32(g_map, 319usize, l928)?;
    l929 = 1116662i64;
    l930 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l931 = s_i32_0;
    ops::i64_store(vm, 0, l931, 0u32, l929)?;
    ops::i64_store(vm, 0, l931, 8u32, l930)?;
    vm.set_mapped_i32(g_map, 320usize, l931)?;
    l932 = 1116663i64;
    l933 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l934 = s_i32_0;
    ops::i64_store(vm, 0, l934, 0u32, l932)?;
    ops::i64_store(vm, 0, l934, 8u32, l933)?;
    vm.set_mapped_i32(g_map, 321usize, l934)?;
    l935 = 1116664i64;
    l936 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l937 = s_i32_0;
    ops::i64_store(vm, 0, l937, 0u32, l935)?;
    ops::i64_store(vm, 0, l937, 8u32, l936)?;
    vm.set_mapped_i32(g_map, 322usize, l937)?;
    l938 = 1116665i64;
    l939 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l940 = s_i32_0;
    ops::i64_store(vm, 0, l940, 0u32, l938)?;
    ops::i64_store(vm, 0, l940, 8u32, l939)?;
    vm.set_mapped_i32(g_map, 323usize, l940)?;
    l941 = 1116666i64;
    l942 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l943 = s_i32_0;
    ops::i64_store(vm, 0, l943, 0u32, l941)?;
    ops::i64_store(vm, 0, l943, 8u32, l942)?;
    vm.set_mapped_i32(g_map, 324usize, l943)?;
    l944 = 1116667i64;
    l945 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l946 = s_i32_0;
    ops::i64_store(vm, 0, l946, 0u32, l944)?;
    ops::i64_store(vm, 0, l946, 8u32, l945)?;
    vm.set_mapped_i32(g_map, 325usize, l946)?;
    l947 = 1116668i64;
    l948 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l949 = s_i32_0;
    ops::i64_store(vm, 0, l949, 0u32, l947)?;
    ops::i64_store(vm, 0, l949, 8u32, l948)?;
    vm.set_mapped_i32(g_map, 326usize, l949)?;
    l950 = 1116669i64;
    l951 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l952 = s_i32_0;
    ops::i64_store(vm, 0, l952, 0u32, l950)?;
    ops::i64_store(vm, 0, l952, 8u32, l951)?;
    vm.set_mapped_i32(g_map, 327usize, l952)?;
    l953 = 1116670i64;
    l954 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l955 = s_i32_0;
    ops::i64_store(vm, 0, l955, 0u32, l953)?;
    ops::i64_store(vm, 0, l955, 8u32, l954)?;
    vm.set_mapped_i32(g_map, 328usize, l955)?;
    l956 = 1116671i64;
    l957 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l958 = s_i32_0;
    ops::i64_store(vm, 0, l958, 0u32, l956)?;
    ops::i64_store(vm, 0, l958, 8u32, l957)?;
    vm.set_mapped_i32(g_map, 329usize, l958)?;
    l959 = 1116672i64;
    l960 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l961 = s_i32_0;
    ops::i64_store(vm, 0, l961, 0u32, l959)?;
    ops::i64_store(vm, 0, l961, 8u32, l960)?;
    vm.set_mapped_i32(g_map, 330usize, l961)?;
    l962 = 1116673i64;
    l963 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l964 = s_i32_0;
    ops::i64_store(vm, 0, l964, 0u32, l962)?;
    ops::i64_store(vm, 0, l964, 8u32, l963)?;
    vm.set_mapped_i32(g_map, 331usize, l964)?;
    l965 = 1116674i64;
    l966 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l967 = s_i32_0;
    ops::i64_store(vm, 0, l967, 0u32, l965)?;
    ops::i64_store(vm, 0, l967, 8u32, l966)?;
    vm.set_mapped_i32(g_map, 332usize, l967)?;
    l968 = 1116675i64;
    l969 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l970 = s_i32_0;
    ops::i64_store(vm, 0, l970, 0u32, l968)?;
    ops::i64_store(vm, 0, l970, 8u32, l969)?;
    vm.set_mapped_i32(g_map, 333usize, l970)?;
    l971 = 1116676i64;
    l972 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l973 = s_i32_0;
    ops::i64_store(vm, 0, l973, 0u32, l971)?;
    ops::i64_store(vm, 0, l973, 8u32, l972)?;
    vm.set_mapped_i32(g_map, 334usize, l973)?;
    l974 = 1116677i64;
    l975 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l976 = s_i32_0;
    ops::i64_store(vm, 0, l976, 0u32, l974)?;
    ops::i64_store(vm, 0, l976, 8u32, l975)?;
    vm.set_mapped_i32(g_map, 335usize, l976)?;
    l977 = 1116678i64;
    l978 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l979 = s_i32_0;
    ops::i64_store(vm, 0, l979, 0u32, l977)?;
    ops::i64_store(vm, 0, l979, 8u32, l978)?;
    vm.set_mapped_i32(g_map, 336usize, l979)?;
    l980 = 1116679i64;
    l981 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l982 = s_i32_0;
    ops::i64_store(vm, 0, l982, 0u32, l980)?;
    ops::i64_store(vm, 0, l982, 8u32, l981)?;
    vm.set_mapped_i32(g_map, 337usize, l982)?;
    l983 = 1116680i64;
    l984 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l985 = s_i32_0;
    ops::i64_store(vm, 0, l985, 0u32, l983)?;
    ops::i64_store(vm, 0, l985, 8u32, l984)?;
    vm.set_mapped_i32(g_map, 338usize, l985)?;
    l986 = 1116681i64;
    l987 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l988 = s_i32_0;
    ops::i64_store(vm, 0, l988, 0u32, l986)?;
    ops::i64_store(vm, 0, l988, 8u32, l987)?;
    vm.set_mapped_i32(g_map, 339usize, l988)?;
    l989 = 1116682i64;
    l990 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l991 = s_i32_0;
    ops::i64_store(vm, 0, l991, 0u32, l989)?;
    ops::i64_store(vm, 0, l991, 8u32, l990)?;
    vm.set_mapped_i32(g_map, 340usize, l991)?;
    l992 = 1116683i64;
    l993 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l994 = s_i32_0;
    ops::i64_store(vm, 0, l994, 0u32, l992)?;
    ops::i64_store(vm, 0, l994, 8u32, l993)?;
    vm.set_mapped_i32(g_map, 341usize, l994)?;
    l995 = 1116684i64;
    l996 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l997 = s_i32_0;
    ops::i64_store(vm, 0, l997, 0u32, l995)?;
    ops::i64_store(vm, 0, l997, 8u32, l996)?;
    vm.set_mapped_i32(g_map, 342usize, l997)?;
    l998 = 1116688i64;
    l999 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1000 = s_i32_0;
    ops::i64_store(vm, 0, l1000, 0u32, l998)?;
    ops::i64_store(vm, 0, l1000, 8u32, l999)?;
    vm.set_mapped_i32(g_map, 343usize, l1000)?;
    l1001 = 1116689i64;
    l1002 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1003 = s_i32_0;
    ops::i64_store(vm, 0, l1003, 0u32, l1001)?;
    ops::i64_store(vm, 0, l1003, 8u32, l1002)?;
    vm.set_mapped_i32(g_map, 344usize, l1003)?;
    l1004 = 1116690i64;
    l1005 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1006 = s_i32_0;
    ops::i64_store(vm, 0, l1006, 0u32, l1004)?;
    ops::i64_store(vm, 0, l1006, 8u32, l1005)?;
    vm.set_mapped_i32(g_map, 345usize, l1006)?;
    l1007 = 1116691i64;
    l1008 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1009 = s_i32_0;
    ops::i64_store(vm, 0, l1009, 0u32, l1007)?;
    ops::i64_store(vm, 0, l1009, 8u32, l1008)?;
    vm.set_mapped_i32(g_map, 346usize, l1009)?;
    l1010 = 1116692i64;
    l1011 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1012 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1012, 0u32, l1010)?;
    ops::i64_store(vm, 0, l1012, 8u32, l1011)?;
    vm.set_mapped_i32(g_map, 347usize, l1012)?;
    l1013 = 1116693i64;
    l1014 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1015 = s_i32_0;
    ops::i64_store(vm, 0, l1015, 0u32, l1013)?;
    ops::i64_store(vm, 0, l1015, 8u32, l1014)?;
    vm.set_mapped_i32(g_map, 348usize, l1015)?;
    l1016 = 1116694i64;
    l1017 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1018 = s_i32_0;
    ops::i64_store(vm, 0, l1018, 0u32, l1016)?;
    ops::i64_store(vm, 0, l1018, 8u32, l1017)?;
    vm.set_mapped_i32(g_map, 349usize, l1018)?;
    l1019 = 1116695i64;
    l1020 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1021 = s_i32_0;
    ops::i64_store(vm, 0, l1021, 0u32, l1019)?;
    ops::i64_store(vm, 0, l1021, 8u32, l1020)?;
    vm.set_mapped_i32(g_map, 350usize, l1021)?;
    l1022 = 1116696i64;
    l1023 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1024 = s_i32_0;
    ops::i64_store(vm, 0, l1024, 0u32, l1022)?;
    ops::i64_store(vm, 0, l1024, 8u32, l1023)?;
    vm.set_mapped_i32(g_map, 351usize, l1024)?;
    l1025 = 1116697i64;
    l1026 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1027 = s_i32_0;
    ops::i64_store(vm, 0, l1027, 0u32, l1025)?;
    ops::i64_store(vm, 0, l1027, 8u32, l1026)?;
    vm.set_mapped_i32(g_map, 352usize, l1027)?;
    l1028 = 1116720i64;
    l1029 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1030 = s_i32_0;
    ops::i64_store(vm, 0, l1030, 0u32, l1028)?;
    ops::i64_store(vm, 0, l1030, 8u32, l1029)?;
    vm.set_mapped_i32(g_map, 353usize, l1030)?;
    l1031 = 1116721i64;
    l1032 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1033 = s_i32_0;
    ops::i64_store(vm, 0, l1033, 0u32, l1031)?;
    ops::i64_store(vm, 0, l1033, 8u32, l1032)?;
    vm.set_mapped_i32(g_map, 354usize, l1033)?;
    l1034 = 1116722i64;
    l1035 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1036 = s_i32_0;
    ops::i64_store(vm, 0, l1036, 0u32, l1034)?;
    ops::i64_store(vm, 0, l1036, 8u32, l1035)?;
    vm.set_mapped_i32(g_map, 355usize, l1036)?;
    l1037 = 1116723i64;
    l1038 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1039 = s_i32_0;
    ops::i64_store(vm, 0, l1039, 0u32, l1037)?;
    ops::i64_store(vm, 0, l1039, 8u32, l1038)?;
    vm.set_mapped_i32(g_map, 356usize, l1039)?;
    l1040 = 1116724i64;
    l1041 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1042 = s_i32_0;
    ops::i64_store(vm, 0, l1042, 0u32, l1040)?;
    ops::i64_store(vm, 0, l1042, 8u32, l1041)?;
    vm.set_mapped_i32(g_map, 357usize, l1042)?;
    l1043 = 1116725i64;
    l1044 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1045 = s_i32_0;
    ops::i64_store(vm, 0, l1045, 0u32, l1043)?;
    ops::i64_store(vm, 0, l1045, 8u32, l1044)?;
    vm.set_mapped_i32(g_map, 358usize, l1045)?;
    l1046 = 1116726i64;
    l1047 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1048 = s_i32_0;
    ops::i64_store(vm, 0, l1048, 0u32, l1046)?;
    ops::i64_store(vm, 0, l1048, 8u32, l1047)?;
    vm.set_mapped_i32(g_map, 359usize, l1048)?;
    l1049 = 1116727i64;
    l1050 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1051 = s_i32_0;
    ops::i64_store(vm, 0, l1051, 0u32, l1049)?;
    ops::i64_store(vm, 0, l1051, 8u32, l1050)?;
    vm.set_mapped_i32(g_map, 360usize, l1051)?;
    l1052 = 1116728i64;
    l1053 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1054 = s_i32_0;
    ops::i64_store(vm, 0, l1054, 0u32, l1052)?;
    ops::i64_store(vm, 0, l1054, 8u32, l1053)?;
    vm.set_mapped_i32(g_map, 361usize, l1054)?;
    l1055 = 1116784i64;
    l1056 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1057 = s_i32_0;
    ops::i64_store(vm, 0, l1057, 0u32, l1055)?;
    ops::i64_store(vm, 0, l1057, 8u32, l1056)?;
    vm.set_mapped_i32(g_map, 362usize, l1057)?;
    l1058 = 1116785i64;
    l1059 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1060 = s_i32_0;
    ops::i64_store(vm, 0, l1060, 0u32, l1058)?;
    ops::i64_store(vm, 0, l1060, 8u32, l1059)?;
    vm.set_mapped_i32(g_map, 363usize, l1060)?;
    l1061 = 1116786i64;
    l1062 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1063 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1063, 0u32, l1061)?;
    ops::i64_store(vm, 0, l1063, 8u32, l1062)?;
    vm.set_mapped_i32(g_map, 364usize, l1063)?;
    l1064 = 1116787i64;
    l1065 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1066 = s_i32_0;
    ops::i64_store(vm, 0, l1066, 0u32, l1064)?;
    ops::i64_store(vm, 0, l1066, 8u32, l1065)?;
    vm.set_mapped_i32(g_map, 365usize, l1066)?;
    l1067 = 1116788i64;
    l1068 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1069 = s_i32_0;
    ops::i64_store(vm, 0, l1069, 0u32, l1067)?;
    ops::i64_store(vm, 0, l1069, 8u32, l1068)?;
    vm.set_mapped_i32(g_map, 366usize, l1069)?;
    l1070 = 1116789i64;
    l1071 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1072 = s_i32_0;
    ops::i64_store(vm, 0, l1072, 0u32, l1070)?;
    ops::i64_store(vm, 0, l1072, 8u32, l1071)?;
    vm.set_mapped_i32(g_map, 367usize, l1072)?;
    l1073 = 1116790i64;
    l1074 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1075 = s_i32_0;
    ops::i64_store(vm, 0, l1075, 0u32, l1073)?;
    ops::i64_store(vm, 0, l1075, 8u32, l1074)?;
    vm.set_mapped_i32(g_map, 368usize, l1075)?;
    l1076 = 1116791i64;
    l1077 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1078 = s_i32_0;
    ops::i64_store(vm, 0, l1078, 0u32, l1076)?;
    ops::i64_store(vm, 0, l1078, 8u32, l1077)?;
    vm.set_mapped_i32(g_map, 369usize, l1078)?;
    l1079 = 1114226i64;
    l1080 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1081 = s_i32_0;
    ops::i64_store(vm, 0, l1081, 0u32, l1079)?;
    ops::i64_store(vm, 0, l1081, 8u32, l1080)?;
    vm.set_mapped_i32(g_map, 370usize, l1081)?;
    l1082 = 1114227i64;
    l1083 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1084 = s_i32_0;
    ops::i64_store(vm, 0, l1084, 0u32, l1082)?;
    ops::i64_store(vm, 0, l1084, 8u32, l1083)?;
    vm.set_mapped_i32(g_map, 371usize, l1084)?;
    l1085 = 1114364i64;
    l1086 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1087 = s_i32_0;
    ops::i64_store(vm, 0, l1087, 0u32, l1085)?;
    ops::i64_store(vm, 0, l1087, 8u32, l1086)?;
    vm.set_mapped_i32(g_map, 372usize, l1087)?;
    l1088 = 1114366i64;
    l1089 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1090 = s_i32_0;
    ops::i64_store(vm, 0, l1090, 0u32, l1088)?;
    ops::i64_store(vm, 0, l1090, 8u32, l1089)?;
    vm.set_mapped_i32(g_map, 373usize, l1090)?;
    l1091 = 1114416i64;
    l1092 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1093 = s_i32_0;
    ops::i64_store(vm, 0, l1093, 0u32, l1091)?;
    ops::i64_store(vm, 0, l1093, 8u32, l1092)?;
    vm.set_mapped_i32(g_map, 374usize, l1093)?;
    l1094 = 1114419i64;
    l1095 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1096 = s_i32_0;
    ops::i64_store(vm, 0, l1096, 0u32, l1094)?;
    ops::i64_store(vm, 0, l1096, 8u32, l1095)?;
    vm.set_mapped_i32(g_map, 375usize, l1096)?;
    l1097 = 1114760i64;
    l1098 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1099 = s_i32_0;
    ops::i64_store(vm, 0, l1099, 0u32, l1097)?;
    ops::i64_store(vm, 0, l1099, 8u32, l1098)?;
    vm.set_mapped_i32(g_map, 376usize, l1099)?;
    l1100 = 1114813i64;
    l1101 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1102 = s_i32_0;
    ops::i64_store(vm, 0, l1102, 0u32, l1100)?;
    ops::i64_store(vm, 0, l1102, 8u32, l1101)?;
    vm.set_mapped_i32(g_map, 377usize, l1102)?;
    l1103 = 1114824i64;
    l1104 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1105 = s_i32_0;
    ops::i64_store(vm, 0, l1105, 0u32, l1103)?;
    ops::i64_store(vm, 0, l1105, 8u32, l1104)?;
    vm.set_mapped_i32(g_map, 378usize, l1105)?;
    l1106 = 1116848i64;
    l1107 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1108 = s_i32_0;
    ops::i64_store(vm, 0, l1108, 0u32, l1106)?;
    ops::i64_store(vm, 0, l1108, 8u32, l1107)?;
    vm.set_mapped_i32(g_map, 379usize, l1108)?;
    l1109 = 1116055i64;
    l1110 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1111 = s_i32_0;
    ops::i64_store(vm, 0, l1111, 0u32, l1109)?;
    ops::i64_store(vm, 0, l1111, 8u32, l1110)?;
    vm.set_mapped_i32(g_map, 380usize, l1111)?;
    l1112 = 1116056i64;
    l1113 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1114 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1114, 0u32, l1112)?;
    ops::i64_store(vm, 0, l1114, 8u32, l1113)?;
    vm.set_mapped_i32(g_map, 381usize, l1114)?;
    l1115 = 1116057i64;
    l1116 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1117 = s_i32_0;
    ops::i64_store(vm, 0, l1117, 0u32, l1115)?;
    ops::i64_store(vm, 0, l1117, 8u32, l1116)?;
    vm.set_mapped_i32(g_map, 382usize, l1117)?;
    l1118 = 1116058i64;
    l1119 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1120 = s_i32_0;
    ops::i64_store(vm, 0, l1120, 0u32, l1118)?;
    ops::i64_store(vm, 0, l1120, 8u32, l1119)?;
    vm.set_mapped_i32(g_map, 383usize, l1120)?;
    l1121 = 1116059i64;
    l1122 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1123 = s_i32_0;
    ops::i64_store(vm, 0, l1123, 0u32, l1121)?;
    ops::i64_store(vm, 0, l1123, 8u32, l1122)?;
    vm.set_mapped_i32(g_map, 384usize, l1123)?;
    l1124 = 1116060i64;
    l1125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1126 = s_i32_0;
    ops::i64_store(vm, 0, l1126, 0u32, l1124)?;
    ops::i64_store(vm, 0, l1126, 8u32, l1125)?;
    vm.set_mapped_i32(g_map, 385usize, l1126)?;
    l1127 = 1116061i64;
    l1128 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1129 = s_i32_0;
    ops::i64_store(vm, 0, l1129, 0u32, l1127)?;
    ops::i64_store(vm, 0, l1129, 8u32, l1128)?;
    vm.set_mapped_i32(g_map, 386usize, l1129)?;
    l1130 = 1116062i64;
    l1131 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1132 = s_i32_0;
    ops::i64_store(vm, 0, l1132, 0u32, l1130)?;
    ops::i64_store(vm, 0, l1132, 8u32, l1131)?;
    vm.set_mapped_i32(g_map, 387usize, l1132)?;
    l1133 = 1116063i64;
    l1134 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1135 = s_i32_0;
    ops::i64_store(vm, 0, l1135, 0u32, l1133)?;
    ops::i64_store(vm, 0, l1135, 8u32, l1134)?;
    vm.set_mapped_i32(g_map, 388usize, l1135)?;
    l1136 = 1116064i64;
    l1137 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1138 = s_i32_0;
    ops::i64_store(vm, 0, l1138, 0u32, l1136)?;
    ops::i64_store(vm, 0, l1138, 8u32, l1137)?;
    vm.set_mapped_i32(g_map, 389usize, l1138)?;
    l1139 = 1116065i64;
    l1140 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1141 = s_i32_0;
    ops::i64_store(vm, 0, l1141, 0u32, l1139)?;
    ops::i64_store(vm, 0, l1141, 8u32, l1140)?;
    vm.set_mapped_i32(g_map, 390usize, l1141)?;
    l1142 = 1116066i64;
    l1143 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1144 = s_i32_0;
    ops::i64_store(vm, 0, l1144, 0u32, l1142)?;
    ops::i64_store(vm, 0, l1144, 8u32, l1143)?;
    vm.set_mapped_i32(g_map, 391usize, l1144)?;
    l1145 = 1116067i64;
    l1146 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1147 = s_i32_0;
    ops::i64_store(vm, 0, l1147, 0u32, l1145)?;
    ops::i64_store(vm, 0, l1147, 8u32, l1146)?;
    vm.set_mapped_i32(g_map, 392usize, l1147)?;
    l1148 = 1116068i64;
    l1149 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1150 = s_i32_0;
    ops::i64_store(vm, 0, l1150, 0u32, l1148)?;
    ops::i64_store(vm, 0, l1150, 8u32, l1149)?;
    vm.set_mapped_i32(g_map, 393usize, l1150)?;
    l1151 = 1116069i64;
    l1152 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1153 = s_i32_0;
    ops::i64_store(vm, 0, l1153, 0u32, l1151)?;
    ops::i64_store(vm, 0, l1153, 8u32, l1152)?;
    vm.set_mapped_i32(g_map, 394usize, l1153)?;
    l1154 = 1116070i64;
    l1155 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1156 = s_i32_0;
    ops::i64_store(vm, 0, l1156, 0u32, l1154)?;
    ops::i64_store(vm, 0, l1156, 8u32, l1155)?;
    vm.set_mapped_i32(g_map, 395usize, l1156)?;
    l1157 = 1116071i64;
    l1158 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1159 = s_i32_0;
    ops::i64_store(vm, 0, l1159, 0u32, l1157)?;
    ops::i64_store(vm, 0, l1159, 8u32, l1158)?;
    vm.set_mapped_i32(g_map, 396usize, l1159)?;
    l1160 = 1116072i64;
    l1161 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1162 = s_i32_0;
    ops::i64_store(vm, 0, l1162, 0u32, l1160)?;
    ops::i64_store(vm, 0, l1162, 8u32, l1161)?;
    vm.set_mapped_i32(g_map, 397usize, l1162)?;
    l1163 = 1116073i64;
    l1164 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1165 = s_i32_0;
    ops::i64_store(vm, 0, l1165, 0u32, l1163)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1165, 8u32, l1164)?;
    vm.set_mapped_i32(g_map, 398usize, l1165)?;
    l1166 = 2228224i64;
    l1167 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1168 = s_i32_0;
    ops::i64_store(vm, 0, l1168, 0u32, l1166)?;
    ops::i64_store(vm, 0, l1168, 8u32, l1167)?;
    vm.set_mapped_i32(g_map, 399usize, l1168)?;
    l1169 = 2228225i64;
    l1170 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1171 = s_i32_0;
    ops::i64_store(vm, 0, l1171, 0u32, l1169)?;
    ops::i64_store(vm, 0, l1171, 8u32, l1170)?;
    vm.set_mapped_i32(g_map, 400usize, l1171)?;
    l1172 = 2228226i64;
    l1173 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1174 = s_i32_0;
    ops::i64_store(vm, 0, l1174, 0u32, l1172)?;
    ops::i64_store(vm, 0, l1174, 8u32, l1173)?;
    vm.set_mapped_i32(g_map, 401usize, l1174)?;
    l1175 = 2228227i64;
    l1176 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1177 = s_i32_0;
    ops::i64_store(vm, 0, l1177, 0u32, l1175)?;
    ops::i64_store(vm, 0, l1177, 8u32, l1176)?;
    vm.set_mapped_i32(g_map, 402usize, l1177)?;
    l1178 = 2228228i64;
    l1179 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1180 = s_i32_0;
    ops::i64_store(vm, 0, l1180, 0u32, l1178)?;
    ops::i64_store(vm, 0, l1180, 8u32, l1179)?;
    vm.set_mapped_i32(g_map, 403usize, l1180)?;
    l1181 = 2228229i64;
    l1182 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1183 = s_i32_0;
    ops::i64_store(vm, 0, l1183, 0u32, l1181)?;
    ops::i64_store(vm, 0, l1183, 8u32, l1182)?;
    vm.set_mapped_i32(g_map, 404usize, l1183)?;
    l1184 = 2228230i64;
    l1185 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1186 = s_i32_0;
    ops::i64_store(vm, 0, l1186, 0u32, l1184)?;
    ops::i64_store(vm, 0, l1186, 8u32, l1185)?;
    vm.set_mapped_i32(g_map, 405usize, l1186)?;
    l1187 = 2228231i64;
    l1188 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1189 = s_i32_0;
    ops::i64_store(vm, 0, l1189, 0u32, l1187)?;
    ops::i64_store(vm, 0, l1189, 8u32, l1188)?;
    vm.set_mapped_i32(g_map, 406usize, l1189)?;
    l1190 = 2228232i64;
    l1191 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1192 = s_i32_0;
    ops::i64_store(vm, 0, l1192, 0u32, l1190)?;
    ops::i64_store(vm, 0, l1192, 8u32, l1191)?;
    vm.set_mapped_i32(g_map, 407usize, l1192)?;
    l1193 = 2228233i64;
    l1194 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1195 = s_i32_0;
    ops::i64_store(vm, 0, l1195, 0u32, l1193)?;
    ops::i64_store(vm, 0, l1195, 8u32, l1194)?;
    vm.set_mapped_i32(g_map, 408usize, l1195)?;
    l1196 = 2228234i64;
    l1197 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1198 = s_i32_0;
    ops::i64_store(vm, 0, l1198, 0u32, l1196)?;
    ops::i64_store(vm, 0, l1198, 8u32, l1197)?;
    vm.set_mapped_i32(g_map, 409usize, l1198)?;
    l1199 = 2228235i64;
    l1200 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1201 = s_i32_0;
    ops::i64_store(vm, 0, l1201, 0u32, l1199)?;
    ops::i64_store(vm, 0, l1201, 8u32, l1200)?;
    vm.set_mapped_i32(g_map, 410usize, l1201)?;
    l1202 = 2228236i64;
    l1203 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1204 = s_i32_0;
    ops::i64_store(vm, 0, l1204, 0u32, l1202)?;
    ops::i64_store(vm, 0, l1204, 8u32, l1203)?;
    vm.set_mapped_i32(g_map, 411usize, l1204)?;
    l1205 = 2228237i64;
    l1206 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1207 = s_i32_0;
    ops::i64_store(vm, 0, l1207, 0u32, l1205)?;
    ops::i64_store(vm, 0, l1207, 8u32, l1206)?;
    vm.set_mapped_i32(g_map, 412usize, l1207)?;
    l1208 = 2228238i64;
    l1209 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1210 = s_i32_0;
    ops::i64_store(vm, 0, l1210, 0u32, l1208)?;
    ops::i64_store(vm, 0, l1210, 8u32, l1209)?;
    vm.set_mapped_i32(g_map, 413usize, l1210)?;
    l1211 = 2228239i64;
    l1212 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1213 = s_i32_0;
    ops::i64_store(vm, 0, l1213, 0u32, l1211)?;
    ops::i64_store(vm, 0, l1213, 8u32, l1212)?;
    vm.set_mapped_i32(g_map, 414usize, l1213)?;
    l1214 = 2228240i64;
    l1215 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1216 = s_i32_0;
    ops::i64_store(vm, 0, l1216, 0u32, l1214)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1216, 8u32, l1215)?;
    vm.set_mapped_i32(g_map, 415usize, l1216)?;
    l1217 = 2228241i64;
    l1218 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1219 = s_i32_0;
    ops::i64_store(vm, 0, l1219, 0u32, l1217)?;
    ops::i64_store(vm, 0, l1219, 8u32, l1218)?;
    vm.set_mapped_i32(g_map, 416usize, l1219)?;
    l1220 = 2228242i64;
    l1221 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1222 = s_i32_0;
    ops::i64_store(vm, 0, l1222, 0u32, l1220)?;
    ops::i64_store(vm, 0, l1222, 8u32, l1221)?;
    vm.set_mapped_i32(g_map, 417usize, l1222)?;
    l1223 = 2228243i64;
    l1224 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1225 = s_i32_0;
    ops::i64_store(vm, 0, l1225, 0u32, l1223)?;
    ops::i64_store(vm, 0, l1225, 8u32, l1224)?;
    vm.set_mapped_i32(g_map, 418usize, l1225)?;
    l1226 = 2228244i64;
    l1227 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1228 = s_i32_0;
    ops::i64_store(vm, 0, l1228, 0u32, l1226)?;
    ops::i64_store(vm, 0, l1228, 8u32, l1227)?;
    vm.set_mapped_i32(g_map, 419usize, l1228)?;
    l1229 = 2228245i64;
    l1230 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1231 = s_i32_0;
    ops::i64_store(vm, 0, l1231, 0u32, l1229)?;
    ops::i64_store(vm, 0, l1231, 8u32, l1230)?;
    vm.set_mapped_i32(g_map, 420usize, l1231)?;
    l1232 = 2228246i64;
    l1233 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1234 = s_i32_0;
    ops::i64_store(vm, 0, l1234, 0u32, l1232)?;
    ops::i64_store(vm, 0, l1234, 8u32, l1233)?;
    vm.set_mapped_i32(g_map, 421usize, l1234)?;
    l1235 = 2228247i64;
    l1236 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1237 = s_i32_0;
    ops::i64_store(vm, 0, l1237, 0u32, l1235)?;
    ops::i64_store(vm, 0, l1237, 8u32, l1236)?;
    vm.set_mapped_i32(g_map, 422usize, l1237)?;
    l1238 = 2228248i64;
    l1239 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1240 = s_i32_0;
    ops::i64_store(vm, 0, l1240, 0u32, l1238)?;
    ops::i64_store(vm, 0, l1240, 8u32, l1239)?;
    vm.set_mapped_i32(g_map, 423usize, l1240)?;
    l1241 = 2228249i64;
    l1242 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1243 = s_i32_0;
    ops::i64_store(vm, 0, l1243, 0u32, l1241)?;
    ops::i64_store(vm, 0, l1243, 8u32, l1242)?;
    vm.set_mapped_i32(g_map, 424usize, l1243)?;
    l1244 = 2228250i64;
    l1245 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1246 = s_i32_0;
    ops::i64_store(vm, 0, l1246, 0u32, l1244)?;
    ops::i64_store(vm, 0, l1246, 8u32, l1245)?;
    vm.set_mapped_i32(g_map, 425usize, l1246)?;
    l1247 = 2228251i64;
    l1248 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1249 = s_i32_0;
    ops::i64_store(vm, 0, l1249, 0u32, l1247)?;
    ops::i64_store(vm, 0, l1249, 8u32, l1248)?;
    vm.set_mapped_i32(g_map, 426usize, l1249)?;
    l1250 = 2228252i64;
    l1251 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1252 = s_i32_0;
    ops::i64_store(vm, 0, l1252, 0u32, l1250)?;
    ops::i64_store(vm, 0, l1252, 8u32, l1251)?;
    vm.set_mapped_i32(g_map, 427usize, l1252)?;
    l1253 = 2228253i64;
    l1254 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1255 = s_i32_0;
    ops::i64_store(vm, 0, l1255, 0u32, l1253)?;
    ops::i64_store(vm, 0, l1255, 8u32, l1254)?;
    vm.set_mapped_i32(g_map, 428usize, l1255)?;
    l1256 = 2228254i64;
    l1257 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1258 = s_i32_0;
    ops::i64_store(vm, 0, l1258, 0u32, l1256)?;
    ops::i64_store(vm, 0, l1258, 8u32, l1257)?;
    vm.set_mapped_i32(g_map, 429usize, l1258)?;
    l1259 = 2228255i64;
    l1260 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1261 = s_i32_0;
    ops::i64_store(vm, 0, l1261, 0u32, l1259)?;
    ops::i64_store(vm, 0, l1261, 8u32, l1260)?;
    vm.set_mapped_i32(g_map, 430usize, l1261)?;
    l1262 = 2228256i64;
    l1263 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1264 = s_i32_0;
    ops::i64_store(vm, 0, l1264, 0u32, l1262)?;
    ops::i64_store(vm, 0, l1264, 8u32, l1263)?;
    vm.set_mapped_i32(g_map, 431usize, l1264)?;
    l1265 = 2228257i64;
    l1266 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1267 = s_i32_0;
    ops::i64_store(vm, 0, l1267, 0u32, l1265)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1267, 8u32, l1266)?;
    vm.set_mapped_i32(g_map, 432usize, l1267)?;
    l1268 = 2228258i64;
    l1269 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1270 = s_i32_0;
    ops::i64_store(vm, 0, l1270, 0u32, l1268)?;
    ops::i64_store(vm, 0, l1270, 8u32, l1269)?;
    vm.set_mapped_i32(g_map, 433usize, l1270)?;
    l1271 = 2228259i64;
    l1272 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1273 = s_i32_0;
    ops::i64_store(vm, 0, l1273, 0u32, l1271)?;
    ops::i64_store(vm, 0, l1273, 8u32, l1272)?;
    vm.set_mapped_i32(g_map, 434usize, l1273)?;
    l1274 = 2228260i64;
    l1275 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1276 = s_i32_0;
    ops::i64_store(vm, 0, l1276, 0u32, l1274)?;
    ops::i64_store(vm, 0, l1276, 8u32, l1275)?;
    vm.set_mapped_i32(g_map, 435usize, l1276)?;
    l1277 = 2228261i64;
    l1278 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1279 = s_i32_0;
    ops::i64_store(vm, 0, l1279, 0u32, l1277)?;
    ops::i64_store(vm, 0, l1279, 8u32, l1278)?;
    vm.set_mapped_i32(g_map, 436usize, l1279)?;
    l1280 = 2228262i64;
    l1281 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1282 = s_i32_0;
    ops::i64_store(vm, 0, l1282, 0u32, l1280)?;
    ops::i64_store(vm, 0, l1282, 8u32, l1281)?;
    vm.set_mapped_i32(g_map, 437usize, l1282)?;
    l1283 = 2228263i64;
    l1284 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1285 = s_i32_0;
    ops::i64_store(vm, 0, l1285, 0u32, l1283)?;
    ops::i64_store(vm, 0, l1285, 8u32, l1284)?;
    vm.set_mapped_i32(g_map, 438usize, l1285)?;
    l1286 = 2228264i64;
    l1287 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1288 = s_i32_0;
    ops::i64_store(vm, 0, l1288, 0u32, l1286)?;
    ops::i64_store(vm, 0, l1288, 8u32, l1287)?;
    vm.set_mapped_i32(g_map, 439usize, l1288)?;
    l1289 = 2228265i64;
    l1290 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1291 = s_i32_0;
    ops::i64_store(vm, 0, l1291, 0u32, l1289)?;
    ops::i64_store(vm, 0, l1291, 8u32, l1290)?;
    vm.set_mapped_i32(g_map, 440usize, l1291)?;
    l1292 = 2228266i64;
    l1293 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1294 = s_i32_0;
    ops::i64_store(vm, 0, l1294, 0u32, l1292)?;
    ops::i64_store(vm, 0, l1294, 8u32, l1293)?;
    vm.set_mapped_i32(g_map, 441usize, l1294)?;
    l1295 = 2228267i64;
    l1296 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1297 = s_i32_0;
    ops::i64_store(vm, 0, l1297, 0u32, l1295)?;
    ops::i64_store(vm, 0, l1297, 8u32, l1296)?;
    vm.set_mapped_i32(g_map, 442usize, l1297)?;
    l1298 = 2228268i64;
    l1299 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1300 = s_i32_0;
    ops::i64_store(vm, 0, l1300, 0u32, l1298)?;
    ops::i64_store(vm, 0, l1300, 8u32, l1299)?;
    vm.set_mapped_i32(g_map, 443usize, l1300)?;
    l1301 = 2228269i64;
    l1302 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1303 = s_i32_0;
    ops::i64_store(vm, 0, l1303, 0u32, l1301)?;
    ops::i64_store(vm, 0, l1303, 8u32, l1302)?;
    vm.set_mapped_i32(g_map, 444usize, l1303)?;
    l1304 = 2228270i64;
    l1305 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1306 = s_i32_0;
    ops::i64_store(vm, 0, l1306, 0u32, l1304)?;
    ops::i64_store(vm, 0, l1306, 8u32, l1305)?;
    vm.set_mapped_i32(g_map, 445usize, l1306)?;
    l1307 = 2228271i64;
    l1308 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1309 = s_i32_0;
    ops::i64_store(vm, 0, l1309, 0u32, l1307)?;
    ops::i64_store(vm, 0, l1309, 8u32, l1308)?;
    vm.set_mapped_i32(g_map, 446usize, l1309)?;
    l1310 = 2228272i64;
    l1311 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1312 = s_i32_0;
    ops::i64_store(vm, 0, l1312, 0u32, l1310)?;
    ops::i64_store(vm, 0, l1312, 8u32, l1311)?;
    vm.set_mapped_i32(g_map, 447usize, l1312)?;
    l1313 = 2228273i64;
    l1314 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1315 = s_i32_0;
    ops::i64_store(vm, 0, l1315, 0u32, l1313)?;
    ops::i64_store(vm, 0, l1315, 8u32, l1314)?;
    vm.set_mapped_i32(g_map, 448usize, l1315)?;
    l1316 = 2228274i64;
    l1317 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1318 = s_i32_0;
    ops::i64_store(vm, 0, l1318, 0u32, l1316)?;
    ops::i64_store(vm, 0, l1318, 8u32, l1317)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 449usize, l1318)?;
    l1319 = 2228275i64;
    l1320 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1321 = s_i32_0;
    ops::i64_store(vm, 0, l1321, 0u32, l1319)?;
    ops::i64_store(vm, 0, l1321, 8u32, l1320)?;
    vm.set_mapped_i32(g_map, 450usize, l1321)?;
    l1322 = 2228276i64;
    l1323 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1324 = s_i32_0;
    ops::i64_store(vm, 0, l1324, 0u32, l1322)?;
    ops::i64_store(vm, 0, l1324, 8u32, l1323)?;
    vm.set_mapped_i32(g_map, 451usize, l1324)?;
    l1325 = 2228277i64;
    l1326 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1327 = s_i32_0;
    ops::i64_store(vm, 0, l1327, 0u32, l1325)?;
    ops::i64_store(vm, 0, l1327, 8u32, l1326)?;
    vm.set_mapped_i32(g_map, 452usize, l1327)?;
    l1328 = 2228278i64;
    l1329 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1330 = s_i32_0;
    ops::i64_store(vm, 0, l1330, 0u32, l1328)?;
    ops::i64_store(vm, 0, l1330, 8u32, l1329)?;
    vm.set_mapped_i32(g_map, 453usize, l1330)?;
    l1331 = 2228279i64;
    l1332 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1333 = s_i32_0;
    ops::i64_store(vm, 0, l1333, 0u32, l1331)?;
    ops::i64_store(vm, 0, l1333, 8u32, l1332)?;
    vm.set_mapped_i32(g_map, 454usize, l1333)?;
    l1334 = 2228280i64;
    l1335 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1336 = s_i32_0;
    ops::i64_store(vm, 0, l1336, 0u32, l1334)?;
    ops::i64_store(vm, 0, l1336, 8u32, l1335)?;
    vm.set_mapped_i32(g_map, 455usize, l1336)?;
    l1337 = 2228281i64;
    l1338 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1339 = s_i32_0;
    ops::i64_store(vm, 0, l1339, 0u32, l1337)?;
    ops::i64_store(vm, 0, l1339, 8u32, l1338)?;
    vm.set_mapped_i32(g_map, 456usize, l1339)?;
    l1340 = 2228282i64;
    l1341 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1342 = s_i32_0;
    ops::i64_store(vm, 0, l1342, 0u32, l1340)?;
    ops::i64_store(vm, 0, l1342, 8u32, l1341)?;
    vm.set_mapped_i32(g_map, 457usize, l1342)?;
    l1343 = 2228283i64;
    l1344 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1345 = s_i32_0;
    ops::i64_store(vm, 0, l1345, 0u32, l1343)?;
    ops::i64_store(vm, 0, l1345, 8u32, l1344)?;
    vm.set_mapped_i32(g_map, 458usize, l1345)?;
    l1346 = 2228284i64;
    l1347 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1348 = s_i32_0;
    ops::i64_store(vm, 0, l1348, 0u32, l1346)?;
    ops::i64_store(vm, 0, l1348, 8u32, l1347)?;
    vm.set_mapped_i32(g_map, 459usize, l1348)?;
    l1349 = 2228285i64;
    l1350 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1351 = s_i32_0;
    ops::i64_store(vm, 0, l1351, 0u32, l1349)?;
    ops::i64_store(vm, 0, l1351, 8u32, l1350)?;
    vm.set_mapped_i32(g_map, 460usize, l1351)?;
    l1352 = 2228286i64;
    l1353 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1354 = s_i32_0;
    ops::i64_store(vm, 0, l1354, 0u32, l1352)?;
    ops::i64_store(vm, 0, l1354, 8u32, l1353)?;
    vm.set_mapped_i32(g_map, 461usize, l1354)?;
    l1355 = 2228287i64;
    l1356 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1357 = s_i32_0;
    ops::i64_store(vm, 0, l1357, 0u32, l1355)?;
    ops::i64_store(vm, 0, l1357, 8u32, l1356)?;
    vm.set_mapped_i32(g_map, 462usize, l1357)?;
    l1358 = 2228288i64;
    l1359 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1360 = s_i32_0;
    ops::i64_store(vm, 0, l1360, 0u32, l1358)?;
    ops::i64_store(vm, 0, l1360, 8u32, l1359)?;
    vm.set_mapped_i32(g_map, 463usize, l1360)?;
    l1361 = 2228289i64;
    l1362 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1363 = s_i32_0;
    ops::i64_store(vm, 0, l1363, 0u32, l1361)?;
    ops::i64_store(vm, 0, l1363, 8u32, l1362)?;
    vm.set_mapped_i32(g_map, 464usize, l1363)?;
    l1364 = 2228290i64;
    l1365 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1366 = s_i32_0;
    ops::i64_store(vm, 0, l1366, 0u32, l1364)?;
    ops::i64_store(vm, 0, l1366, 8u32, l1365)?;
    vm.set_mapped_i32(g_map, 465usize, l1366)?;
    l1367 = 2228291i64;
    l1368 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1369 = s_i32_0;
    ops::i64_store(vm, 0, l1369, 0u32, l1367)?;
    ops::i64_store(vm, 0, l1369, 8u32, l1368)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 466usize, l1369)?;
    l1370 = 2228292i64;
    l1371 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1372 = s_i32_0;
    ops::i64_store(vm, 0, l1372, 0u32, l1370)?;
    ops::i64_store(vm, 0, l1372, 8u32, l1371)?;
    vm.set_mapped_i32(g_map, 467usize, l1372)?;
    l1373 = 2228293i64;
    l1374 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1375 = s_i32_0;
    ops::i64_store(vm, 0, l1375, 0u32, l1373)?;
    ops::i64_store(vm, 0, l1375, 8u32, l1374)?;
    vm.set_mapped_i32(g_map, 468usize, l1375)?;
    l1376 = 2228294i64;
    l1377 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1378 = s_i32_0;
    ops::i64_store(vm, 0, l1378, 0u32, l1376)?;
    ops::i64_store(vm, 0, l1378, 8u32, l1377)?;
    vm.set_mapped_i32(g_map, 469usize, l1378)?;
    l1379 = 2228295i64;
    l1380 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1381 = s_i32_0;
    ops::i64_store(vm, 0, l1381, 0u32, l1379)?;
    ops::i64_store(vm, 0, l1381, 8u32, l1380)?;
    vm.set_mapped_i32(g_map, 470usize, l1381)?;
    l1382 = 2228296i64;
    l1383 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1384 = s_i32_0;
    ops::i64_store(vm, 0, l1384, 0u32, l1382)?;
    ops::i64_store(vm, 0, l1384, 8u32, l1383)?;
    vm.set_mapped_i32(g_map, 471usize, l1384)?;
    l1385 = 2228297i64;
    l1386 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1387 = s_i32_0;
    ops::i64_store(vm, 0, l1387, 0u32, l1385)?;
    ops::i64_store(vm, 0, l1387, 8u32, l1386)?;
    vm.set_mapped_i32(g_map, 472usize, l1387)?;
    l1388 = 2228298i64;
    l1389 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1390 = s_i32_0;
    ops::i64_store(vm, 0, l1390, 0u32, l1388)?;
    ops::i64_store(vm, 0, l1390, 8u32, l1389)?;
    vm.set_mapped_i32(g_map, 473usize, l1390)?;
    l1391 = 2228299i64;
    l1392 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1393 = s_i32_0;
    ops::i64_store(vm, 0, l1393, 0u32, l1391)?;
    ops::i64_store(vm, 0, l1393, 8u32, l1392)?;
    vm.set_mapped_i32(g_map, 474usize, l1393)?;
    l1394 = 2228300i64;
    l1395 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1396 = s_i32_0;
    ops::i64_store(vm, 0, l1396, 0u32, l1394)?;
    ops::i64_store(vm, 0, l1396, 8u32, l1395)?;
    vm.set_mapped_i32(g_map, 475usize, l1396)?;
    l1397 = 2228301i64;
    l1398 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1399 = s_i32_0;
    ops::i64_store(vm, 0, l1399, 0u32, l1397)?;
    ops::i64_store(vm, 0, l1399, 8u32, l1398)?;
    vm.set_mapped_i32(g_map, 476usize, l1399)?;
    l1400 = 2228302i64;
    l1401 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1402 = s_i32_0;
    ops::i64_store(vm, 0, l1402, 0u32, l1400)?;
    ops::i64_store(vm, 0, l1402, 8u32, l1401)?;
    vm.set_mapped_i32(g_map, 477usize, l1402)?;
    l1403 = 2228303i64;
    l1404 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1405 = s_i32_0;
    ops::i64_store(vm, 0, l1405, 0u32, l1403)?;
    ops::i64_store(vm, 0, l1405, 8u32, l1404)?;
    vm.set_mapped_i32(g_map, 478usize, l1405)?;
    l1406 = 2228304i64;
    l1407 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1408 = s_i32_0;
    ops::i64_store(vm, 0, l1408, 0u32, l1406)?;
    ops::i64_store(vm, 0, l1408, 8u32, l1407)?;
    vm.set_mapped_i32(g_map, 479usize, l1408)?;
    l1409 = 2228305i64;
    l1410 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1411 = s_i32_0;
    ops::i64_store(vm, 0, l1411, 0u32, l1409)?;
    ops::i64_store(vm, 0, l1411, 8u32, l1410)?;
    vm.set_mapped_i32(g_map, 480usize, l1411)?;
    l1412 = 2228306i64;
    l1413 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1414 = s_i32_0;
    ops::i64_store(vm, 0, l1414, 0u32, l1412)?;
    ops::i64_store(vm, 0, l1414, 8u32, l1413)?;
    vm.set_mapped_i32(g_map, 481usize, l1414)?;
    l1415 = 2228307i64;
    l1416 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1417 = s_i32_0;
    ops::i64_store(vm, 0, l1417, 0u32, l1415)?;
    ops::i64_store(vm, 0, l1417, 8u32, l1416)?;
    vm.set_mapped_i32(g_map, 482usize, l1417)?;
    l1418 = 2228308i64;
    l1419 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1420 = s_i32_0;
    ops::i64_store(vm, 0, l1420, 0u32, l1418)?;
    ops::i64_store(vm, 0, l1420, 8u32, l1419)?;
    vm.set_mapped_i32(g_map, 483usize, l1420)?;
    vm.deduct_1(host)?;
    l1421 = 2228309i64;
    l1422 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1423 = s_i32_0;
    ops::i64_store(vm, 0, l1423, 0u32, l1421)?;
    ops::i64_store(vm, 0, l1423, 8u32, l1422)?;
    vm.set_mapped_i32(g_map, 484usize, l1423)?;
    l1424 = 2228310i64;
    l1425 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1426 = s_i32_0;
    ops::i64_store(vm, 0, l1426, 0u32, l1424)?;
    ops::i64_store(vm, 0, l1426, 8u32, l1425)?;
    vm.set_mapped_i32(g_map, 485usize, l1426)?;
    l1427 = 2228311i64;
    l1428 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1429 = s_i32_0;
    ops::i64_store(vm, 0, l1429, 0u32, l1427)?;
    ops::i64_store(vm, 0, l1429, 8u32, l1428)?;
    vm.set_mapped_i32(g_map, 486usize, l1429)?;
    l1430 = 2228312i64;
    l1431 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1432 = s_i32_0;
    ops::i64_store(vm, 0, l1432, 0u32, l1430)?;
    ops::i64_store(vm, 0, l1432, 8u32, l1431)?;
    vm.set_mapped_i32(g_map, 487usize, l1432)?;
    l1433 = 2228313i64;
    l1434 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1435 = s_i32_0;
    ops::i64_store(vm, 0, l1435, 0u32, l1433)?;
    ops::i64_store(vm, 0, l1435, 8u32, l1434)?;
    vm.set_mapped_i32(g_map, 488usize, l1435)?;
    l1436 = 2228314i64;
    l1437 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1438 = s_i32_0;
    ops::i64_store(vm, 0, l1438, 0u32, l1436)?;
    ops::i64_store(vm, 0, l1438, 8u32, l1437)?;
    vm.set_mapped_i32(g_map, 489usize, l1438)?;
    l1439 = 2228315i64;
    l1440 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1441 = s_i32_0;
    ops::i64_store(vm, 0, l1441, 0u32, l1439)?;
    ops::i64_store(vm, 0, l1441, 8u32, l1440)?;
    vm.set_mapped_i32(g_map, 490usize, l1441)?;
    l1442 = 2228316i64;
    l1443 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1444 = s_i32_0;
    ops::i64_store(vm, 0, l1444, 0u32, l1442)?;
    ops::i64_store(vm, 0, l1444, 8u32, l1443)?;
    vm.set_mapped_i32(g_map, 491usize, l1444)?;
    l1445 = 2228317i64;
    l1446 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1447 = s_i32_0;
    ops::i64_store(vm, 0, l1447, 0u32, l1445)?;
    ops::i64_store(vm, 0, l1447, 8u32, l1446)?;
    vm.set_mapped_i32(g_map, 492usize, l1447)?;
    l1448 = 2228318i64;
    l1449 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1450 = s_i32_0;
    ops::i64_store(vm, 0, l1450, 0u32, l1448)?;
    ops::i64_store(vm, 0, l1450, 8u32, l1449)?;
    vm.set_mapped_i32(g_map, 493usize, l1450)?;
    l1451 = 2228319i64;
    l1452 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1453 = s_i32_0;
    ops::i64_store(vm, 0, l1453, 0u32, l1451)?;
    ops::i64_store(vm, 0, l1453, 8u32, l1452)?;
    vm.set_mapped_i32(g_map, 494usize, l1453)?;
    l1454 = 2228320i64;
    l1455 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1456 = s_i32_0;
    ops::i64_store(vm, 0, l1456, 0u32, l1454)?;
    ops::i64_store(vm, 0, l1456, 8u32, l1455)?;
    vm.set_mapped_i32(g_map, 495usize, l1456)?;
    l1457 = 2228321i64;
    l1458 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1459 = s_i32_0;
    ops::i64_store(vm, 0, l1459, 0u32, l1457)?;
    ops::i64_store(vm, 0, l1459, 8u32, l1458)?;
    vm.set_mapped_i32(g_map, 496usize, l1459)?;
    l1460 = 2228322i64;
    l1461 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1462 = s_i32_0;
    ops::i64_store(vm, 0, l1462, 0u32, l1460)?;
    ops::i64_store(vm, 0, l1462, 8u32, l1461)?;
    vm.set_mapped_i32(g_map, 497usize, l1462)?;
    l1463 = 2228323i64;
    l1464 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1465 = s_i32_0;
    ops::i64_store(vm, 0, l1465, 0u32, l1463)?;
    ops::i64_store(vm, 0, l1465, 8u32, l1464)?;
    vm.set_mapped_i32(g_map, 498usize, l1465)?;
    l1466 = 2228324i64;
    l1467 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1468 = s_i32_0;
    ops::i64_store(vm, 0, l1468, 0u32, l1466)?;
    ops::i64_store(vm, 0, l1468, 8u32, l1467)?;
    vm.set_mapped_i32(g_map, 499usize, l1468)?;
    l1469 = 2228325i64;
    l1470 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1471 = s_i32_0;
    ops::i64_store(vm, 0, l1471, 0u32, l1469)?;
    ops::i64_store(vm, 0, l1471, 8u32, l1470)?;
    vm.set_mapped_i32(g_map, 500usize, l1471)?;
    vm.deduct_1(host)?;
    l1472 = 2228326i64;
    l1473 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1474 = s_i32_0;
    ops::i64_store(vm, 0, l1474, 0u32, l1472)?;
    ops::i64_store(vm, 0, l1474, 8u32, l1473)?;
    vm.set_mapped_i32(g_map, 501usize, l1474)?;
    l1475 = 2228327i64;
    l1476 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1477 = s_i32_0;
    ops::i64_store(vm, 0, l1477, 0u32, l1475)?;
    ops::i64_store(vm, 0, l1477, 8u32, l1476)?;
    vm.set_mapped_i32(g_map, 502usize, l1477)?;
    l1478 = 2228328i64;
    l1479 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1480 = s_i32_0;
    ops::i64_store(vm, 0, l1480, 0u32, l1478)?;
    ops::i64_store(vm, 0, l1480, 8u32, l1479)?;
    vm.set_mapped_i32(g_map, 503usize, l1480)?;
    l1481 = 2228329i64;
    l1482 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1483 = s_i32_0;
    ops::i64_store(vm, 0, l1483, 0u32, l1481)?;
    ops::i64_store(vm, 0, l1483, 8u32, l1482)?;
    vm.set_mapped_i32(g_map, 504usize, l1483)?;
    l1484 = 2228330i64;
    l1485 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1486 = s_i32_0;
    ops::i64_store(vm, 0, l1486, 0u32, l1484)?;
    ops::i64_store(vm, 0, l1486, 8u32, l1485)?;
    vm.set_mapped_i32(g_map, 505usize, l1486)?;
    l1487 = 2228331i64;
    l1488 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1489 = s_i32_0;
    ops::i64_store(vm, 0, l1489, 0u32, l1487)?;
    ops::i64_store(vm, 0, l1489, 8u32, l1488)?;
    vm.set_mapped_i32(g_map, 506usize, l1489)?;
    l1490 = 2228332i64;
    l1491 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1492 = s_i32_0;
    ops::i64_store(vm, 0, l1492, 0u32, l1490)?;
    ops::i64_store(vm, 0, l1492, 8u32, l1491)?;
    vm.set_mapped_i32(g_map, 507usize, l1492)?;
    l1493 = 2228333i64;
    l1494 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1495 = s_i32_0;
    ops::i64_store(vm, 0, l1495, 0u32, l1493)?;
    ops::i64_store(vm, 0, l1495, 8u32, l1494)?;
    vm.set_mapped_i32(g_map, 508usize, l1495)?;
    l1496 = 2228334i64;
    l1497 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1498 = s_i32_0;
    ops::i64_store(vm, 0, l1498, 0u32, l1496)?;
    ops::i64_store(vm, 0, l1498, 8u32, l1497)?;
    vm.set_mapped_i32(g_map, 509usize, l1498)?;
    l1499 = 2228335i64;
    l1500 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1501 = s_i32_0;
    ops::i64_store(vm, 0, l1501, 0u32, l1499)?;
    ops::i64_store(vm, 0, l1501, 8u32, l1500)?;
    vm.set_mapped_i32(g_map, 510usize, l1501)?;
    l1502 = 2228336i64;
    l1503 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1504 = s_i32_0;
    ops::i64_store(vm, 0, l1504, 0u32, l1502)?;
    ops::i64_store(vm, 0, l1504, 8u32, l1503)?;
    vm.set_mapped_i32(g_map, 511usize, l1504)?;
    l1505 = 2228337i64;
    l1506 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1507 = s_i32_0;
    ops::i64_store(vm, 0, l1507, 0u32, l1505)?;
    ops::i64_store(vm, 0, l1507, 8u32, l1506)?;
    vm.set_mapped_i32(g_map, 512usize, l1507)?;
    l1508 = 2228338i64;
    l1509 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1510 = s_i32_0;
    ops::i64_store(vm, 0, l1510, 0u32, l1508)?;
    ops::i64_store(vm, 0, l1510, 8u32, l1509)?;
    vm.set_mapped_i32(g_map, 513usize, l1510)?;
    l1511 = 2228339i64;
    l1512 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1513 = s_i32_0;
    ops::i64_store(vm, 0, l1513, 0u32, l1511)?;
    ops::i64_store(vm, 0, l1513, 8u32, l1512)?;
    vm.set_mapped_i32(g_map, 514usize, l1513)?;
    l1514 = 2228340i64;
    l1515 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1516 = s_i32_0;
    ops::i64_store(vm, 0, l1516, 0u32, l1514)?;
    ops::i64_store(vm, 0, l1516, 8u32, l1515)?;
    vm.set_mapped_i32(g_map, 515usize, l1516)?;
    l1517 = 2228341i64;
    l1518 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1519 = s_i32_0;
    ops::i64_store(vm, 0, l1519, 0u32, l1517)?;
    ops::i64_store(vm, 0, l1519, 8u32, l1518)?;
    vm.set_mapped_i32(g_map, 516usize, l1519)?;
    l1520 = 2228342i64;
    l1521 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1522 = s_i32_0;
    ops::i64_store(vm, 0, l1522, 0u32, l1520)?;
    ops::i64_store(vm, 0, l1522, 8u32, l1521)?;
    vm.set_mapped_i32(g_map, 517usize, l1522)?;
    l1523 = 2228343i64;
    vm.deduct_1(host)?;
    l1524 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1525 = s_i32_0;
    ops::i64_store(vm, 0, l1525, 0u32, l1523)?;
    ops::i64_store(vm, 0, l1525, 8u32, l1524)?;
    vm.set_mapped_i32(g_map, 518usize, l1525)?;
    l1526 = 2228344i64;
    l1527 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1528 = s_i32_0;
    ops::i64_store(vm, 0, l1528, 0u32, l1526)?;
    ops::i64_store(vm, 0, l1528, 8u32, l1527)?;
    vm.set_mapped_i32(g_map, 519usize, l1528)?;
    l1529 = 2228345i64;
    l1530 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1531 = s_i32_0;
    ops::i64_store(vm, 0, l1531, 0u32, l1529)?;
    ops::i64_store(vm, 0, l1531, 8u32, l1530)?;
    vm.set_mapped_i32(g_map, 520usize, l1531)?;
    l1532 = 2228346i64;
    l1533 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1534 = s_i32_0;
    ops::i64_store(vm, 0, l1534, 0u32, l1532)?;
    ops::i64_store(vm, 0, l1534, 8u32, l1533)?;
    vm.set_mapped_i32(g_map, 521usize, l1534)?;
    l1535 = 2228347i64;
    l1536 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1537 = s_i32_0;
    ops::i64_store(vm, 0, l1537, 0u32, l1535)?;
    ops::i64_store(vm, 0, l1537, 8u32, l1536)?;
    vm.set_mapped_i32(g_map, 522usize, l1537)?;
    l1538 = 2228348i64;
    l1539 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1540 = s_i32_0;
    ops::i64_store(vm, 0, l1540, 0u32, l1538)?;
    ops::i64_store(vm, 0, l1540, 8u32, l1539)?;
    vm.set_mapped_i32(g_map, 523usize, l1540)?;
    l1541 = 2228349i64;
    l1542 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1543 = s_i32_0;
    ops::i64_store(vm, 0, l1543, 0u32, l1541)?;
    ops::i64_store(vm, 0, l1543, 8u32, l1542)?;
    vm.set_mapped_i32(g_map, 524usize, l1543)?;
    l1544 = 2228350i64;
    l1545 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1546 = s_i32_0;
    ops::i64_store(vm, 0, l1546, 0u32, l1544)?;
    ops::i64_store(vm, 0, l1546, 8u32, l1545)?;
    vm.set_mapped_i32(g_map, 525usize, l1546)?;
    l1547 = 2228351i64;
    l1548 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1549 = s_i32_0;
    ops::i64_store(vm, 0, l1549, 0u32, l1547)?;
    ops::i64_store(vm, 0, l1549, 8u32, l1548)?;
    vm.set_mapped_i32(g_map, 526usize, l1549)?;
    l1550 = 2228352i64;
    l1551 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1552 = s_i32_0;
    ops::i64_store(vm, 0, l1552, 0u32, l1550)?;
    ops::i64_store(vm, 0, l1552, 8u32, l1551)?;
    vm.set_mapped_i32(g_map, 527usize, l1552)?;
    l1553 = 2228353i64;
    l1554 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1555 = s_i32_0;
    ops::i64_store(vm, 0, l1555, 0u32, l1553)?;
    ops::i64_store(vm, 0, l1555, 8u32, l1554)?;
    vm.set_mapped_i32(g_map, 528usize, l1555)?;
    l1556 = 2228354i64;
    l1557 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1558 = s_i32_0;
    ops::i64_store(vm, 0, l1558, 0u32, l1556)?;
    ops::i64_store(vm, 0, l1558, 8u32, l1557)?;
    vm.set_mapped_i32(g_map, 529usize, l1558)?;
    l1559 = 2228355i64;
    l1560 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1561 = s_i32_0;
    ops::i64_store(vm, 0, l1561, 0u32, l1559)?;
    ops::i64_store(vm, 0, l1561, 8u32, l1560)?;
    vm.set_mapped_i32(g_map, 530usize, l1561)?;
    l1562 = 2228356i64;
    l1563 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1564 = s_i32_0;
    ops::i64_store(vm, 0, l1564, 0u32, l1562)?;
    ops::i64_store(vm, 0, l1564, 8u32, l1563)?;
    vm.set_mapped_i32(g_map, 531usize, l1564)?;
    l1565 = 2228357i64;
    l1566 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1567 = s_i32_0;
    ops::i64_store(vm, 0, l1567, 0u32, l1565)?;
    ops::i64_store(vm, 0, l1567, 8u32, l1566)?;
    vm.set_mapped_i32(g_map, 532usize, l1567)?;
    l1568 = 2228358i64;
    l1569 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1570 = s_i32_0;
    ops::i64_store(vm, 0, l1570, 0u32, l1568)?;
    ops::i64_store(vm, 0, l1570, 8u32, l1569)?;
    vm.set_mapped_i32(g_map, 533usize, l1570)?;
    l1571 = 2228359i64;
    l1572 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1573 = s_i32_0;
    ops::i64_store(vm, 0, l1573, 0u32, l1571)?;
    ops::i64_store(vm, 0, l1573, 8u32, l1572)?;
    vm.set_mapped_i32(g_map, 534usize, l1573)?;
    l1574 = 2228360i64;
    vm.deduct_1(host)?;
    l1575 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1576 = s_i32_0;
    ops::i64_store(vm, 0, l1576, 0u32, l1574)?;
    ops::i64_store(vm, 0, l1576, 8u32, l1575)?;
    vm.set_mapped_i32(g_map, 535usize, l1576)?;
    l1577 = 2228361i64;
    l1578 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1579 = s_i32_0;
    ops::i64_store(vm, 0, l1579, 0u32, l1577)?;
    ops::i64_store(vm, 0, l1579, 8u32, l1578)?;
    vm.set_mapped_i32(g_map, 536usize, l1579)?;
    l1580 = 2228362i64;
    l1581 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1582 = s_i32_0;
    ops::i64_store(vm, 0, l1582, 0u32, l1580)?;
    ops::i64_store(vm, 0, l1582, 8u32, l1581)?;
    vm.set_mapped_i32(g_map, 537usize, l1582)?;
    l1583 = 2228363i64;
    l1584 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1585 = s_i32_0;
    ops::i64_store(vm, 0, l1585, 0u32, l1583)?;
    ops::i64_store(vm, 0, l1585, 8u32, l1584)?;
    vm.set_mapped_i32(g_map, 538usize, l1585)?;
    l1586 = 2228364i64;
    l1587 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1588 = s_i32_0;
    ops::i64_store(vm, 0, l1588, 0u32, l1586)?;
    ops::i64_store(vm, 0, l1588, 8u32, l1587)?;
    vm.set_mapped_i32(g_map, 539usize, l1588)?;
    l1589 = 2228365i64;
    l1590 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1591 = s_i32_0;
    ops::i64_store(vm, 0, l1591, 0u32, l1589)?;
    ops::i64_store(vm, 0, l1591, 8u32, l1590)?;
    vm.set_mapped_i32(g_map, 540usize, l1591)?;
    l1592 = 2228366i64;
    l1593 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1594 = s_i32_0;
    ops::i64_store(vm, 0, l1594, 0u32, l1592)?;
    ops::i64_store(vm, 0, l1594, 8u32, l1593)?;
    vm.set_mapped_i32(g_map, 541usize, l1594)?;
    l1595 = 2228367i64;
    l1596 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1597 = s_i32_0;
    ops::i64_store(vm, 0, l1597, 0u32, l1595)?;
    ops::i64_store(vm, 0, l1597, 8u32, l1596)?;
    vm.set_mapped_i32(g_map, 542usize, l1597)?;
    l1598 = 2228368i64;
    l1599 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1600 = s_i32_0;
    ops::i64_store(vm, 0, l1600, 0u32, l1598)?;
    ops::i64_store(vm, 0, l1600, 8u32, l1599)?;
    vm.set_mapped_i32(g_map, 543usize, l1600)?;
    l1601 = 2228369i64;
    l1602 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1603 = s_i32_0;
    ops::i64_store(vm, 0, l1603, 0u32, l1601)?;
    ops::i64_store(vm, 0, l1603, 8u32, l1602)?;
    vm.set_mapped_i32(g_map, 544usize, l1603)?;
    l1604 = 2228370i64;
    l1605 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1606 = s_i32_0;
    ops::i64_store(vm, 0, l1606, 0u32, l1604)?;
    ops::i64_store(vm, 0, l1606, 8u32, l1605)?;
    vm.set_mapped_i32(g_map, 545usize, l1606)?;
    l1607 = 2228371i64;
    l1608 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1609 = s_i32_0;
    ops::i64_store(vm, 0, l1609, 0u32, l1607)?;
    ops::i64_store(vm, 0, l1609, 8u32, l1608)?;
    vm.set_mapped_i32(g_map, 546usize, l1609)?;
    l1610 = 2228372i64;
    l1611 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1612 = s_i32_0;
    ops::i64_store(vm, 0, l1612, 0u32, l1610)?;
    ops::i64_store(vm, 0, l1612, 8u32, l1611)?;
    vm.set_mapped_i32(g_map, 547usize, l1612)?;
    l1613 = 2228373i64;
    l1614 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1615 = s_i32_0;
    ops::i64_store(vm, 0, l1615, 0u32, l1613)?;
    ops::i64_store(vm, 0, l1615, 8u32, l1614)?;
    vm.set_mapped_i32(g_map, 548usize, l1615)?;
    l1616 = 2228374i64;
    l1617 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1618 = s_i32_0;
    ops::i64_store(vm, 0, l1618, 0u32, l1616)?;
    ops::i64_store(vm, 0, l1618, 8u32, l1617)?;
    vm.set_mapped_i32(g_map, 549usize, l1618)?;
    l1619 = 2228375i64;
    l1620 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1621 = s_i32_0;
    ops::i64_store(vm, 0, l1621, 0u32, l1619)?;
    ops::i64_store(vm, 0, l1621, 8u32, l1620)?;
    vm.set_mapped_i32(g_map, 550usize, l1621)?;
    l1622 = 2228376i64;
    l1623 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1624 = s_i32_0;
    ops::i64_store(vm, 0, l1624, 0u32, l1622)?;
    ops::i64_store(vm, 0, l1624, 8u32, l1623)?;
    vm.set_mapped_i32(g_map, 551usize, l1624)?;
    l1625 = 2228377i64;
    l1626 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1627 = s_i32_0;
    ops::i64_store(vm, 0, l1627, 0u32, l1625)?;
    ops::i64_store(vm, 0, l1627, 8u32, l1626)?;
    vm.set_mapped_i32(g_map, 552usize, l1627)?;
    l1628 = 2228378i64;
    l1629 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1630 = s_i32_0;
    ops::i64_store(vm, 0, l1630, 0u32, l1628)?;
    ops::i64_store(vm, 0, l1630, 8u32, l1629)?;
    vm.set_mapped_i32(g_map, 553usize, l1630)?;
    l1631 = 2228379i64;
    l1632 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1633 = s_i32_0;
    ops::i64_store(vm, 0, l1633, 0u32, l1631)?;
    ops::i64_store(vm, 0, l1633, 8u32, l1632)?;
    vm.set_mapped_i32(g_map, 554usize, l1633)?;
    l1634 = 2228380i64;
    l1635 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1636 = s_i32_0;
    ops::i64_store(vm, 0, l1636, 0u32, l1634)?;
    ops::i64_store(vm, 0, l1636, 8u32, l1635)?;
    vm.set_mapped_i32(g_map, 555usize, l1636)?;
    l1637 = 2228381i64;
    l1638 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1639 = s_i32_0;
    ops::i64_store(vm, 0, l1639, 0u32, l1637)?;
    ops::i64_store(vm, 0, l1639, 8u32, l1638)?;
    vm.set_mapped_i32(g_map, 556usize, l1639)?;
    l1640 = 2228382i64;
    l1641 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1642 = s_i32_0;
    ops::i64_store(vm, 0, l1642, 0u32, l1640)?;
    ops::i64_store(vm, 0, l1642, 8u32, l1641)?;
    vm.set_mapped_i32(g_map, 557usize, l1642)?;
    l1643 = 2228383i64;
    l1644 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1645 = s_i32_0;
    ops::i64_store(vm, 0, l1645, 0u32, l1643)?;
    ops::i64_store(vm, 0, l1645, 8u32, l1644)?;
    vm.set_mapped_i32(g_map, 558usize, l1645)?;
    l1646 = 2228384i64;
    l1647 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1648 = s_i32_0;
    ops::i64_store(vm, 0, l1648, 0u32, l1646)?;
    ops::i64_store(vm, 0, l1648, 8u32, l1647)?;
    vm.set_mapped_i32(g_map, 559usize, l1648)?;
    l1649 = 2228385i64;
    l1650 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1651 = s_i32_0;
    ops::i64_store(vm, 0, l1651, 0u32, l1649)?;
    ops::i64_store(vm, 0, l1651, 8u32, l1650)?;
    vm.set_mapped_i32(g_map, 560usize, l1651)?;
    l1652 = 2228386i64;
    l1653 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1654 = s_i32_0;
    ops::i64_store(vm, 0, l1654, 0u32, l1652)?;
    ops::i64_store(vm, 0, l1654, 8u32, l1653)?;
    vm.set_mapped_i32(g_map, 561usize, l1654)?;
    l1655 = 2228387i64;
    l1656 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1657 = s_i32_0;
    ops::i64_store(vm, 0, l1657, 0u32, l1655)?;
    ops::i64_store(vm, 0, l1657, 8u32, l1656)?;
    vm.set_mapped_i32(g_map, 562usize, l1657)?;
    l1658 = 2228388i64;
    l1659 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1660 = s_i32_0;
    ops::i64_store(vm, 0, l1660, 0u32, l1658)?;
    ops::i64_store(vm, 0, l1660, 8u32, l1659)?;
    vm.set_mapped_i32(g_map, 563usize, l1660)?;
    l1661 = 2228389i64;
    l1662 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1663 = s_i32_0;
    ops::i64_store(vm, 0, l1663, 0u32, l1661)?;
    ops::i64_store(vm, 0, l1663, 8u32, l1662)?;
    vm.set_mapped_i32(g_map, 564usize, l1663)?;
    l1664 = 2228390i64;
    l1665 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1666 = s_i32_0;
    ops::i64_store(vm, 0, l1666, 0u32, l1664)?;
    ops::i64_store(vm, 0, l1666, 8u32, l1665)?;
    vm.set_mapped_i32(g_map, 565usize, l1666)?;
    l1667 = 2228391i64;
    l1668 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1669 = s_i32_0;
    ops::i64_store(vm, 0, l1669, 0u32, l1667)?;
    ops::i64_store(vm, 0, l1669, 8u32, l1668)?;
    vm.set_mapped_i32(g_map, 566usize, l1669)?;
    l1670 = 2228392i64;
    l1671 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1672 = s_i32_0;
    ops::i64_store(vm, 0, l1672, 0u32, l1670)?;
    ops::i64_store(vm, 0, l1672, 8u32, l1671)?;
    vm.set_mapped_i32(g_map, 567usize, l1672)?;
    l1673 = 2228393i64;
    l1674 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1675 = s_i32_0;
    ops::i64_store(vm, 0, l1675, 0u32, l1673)?;
    ops::i64_store(vm, 0, l1675, 8u32, l1674)?;
    vm.set_mapped_i32(g_map, 568usize, l1675)?;
    l1676 = 2228394i64;
    l1677 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1678 = s_i32_0;
    ops::i64_store(vm, 0, l1678, 0u32, l1676)?;
    ops::i64_store(vm, 0, l1678, 8u32, l1677)?;
    vm.set_mapped_i32(g_map, 569usize, l1678)?;
    l1679 = 2228395i64;
    l1680 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1681 = s_i32_0;
    ops::i64_store(vm, 0, l1681, 0u32, l1679)?;
    ops::i64_store(vm, 0, l1681, 8u32, l1680)?;
    vm.set_mapped_i32(g_map, 570usize, l1681)?;
    l1682 = 2228396i64;
    l1683 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1684 = s_i32_0;
    ops::i64_store(vm, 0, l1684, 0u32, l1682)?;
    ops::i64_store(vm, 0, l1684, 8u32, l1683)?;
    vm.set_mapped_i32(g_map, 571usize, l1684)?;
    l1685 = 2228397i64;
    l1686 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1687 = s_i32_0;
    ops::i64_store(vm, 0, l1687, 0u32, l1685)?;
    ops::i64_store(vm, 0, l1687, 8u32, l1686)?;
    vm.set_mapped_i32(g_map, 572usize, l1687)?;
    l1688 = 2228398i64;
    l1689 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1690 = s_i32_0;
    ops::i64_store(vm, 0, l1690, 0u32, l1688)?;
    ops::i64_store(vm, 0, l1690, 8u32, l1689)?;
    vm.set_mapped_i32(g_map, 573usize, l1690)?;
    l1691 = 2228399i64;
    l1692 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1693 = s_i32_0;
    ops::i64_store(vm, 0, l1693, 0u32, l1691)?;
    ops::i64_store(vm, 0, l1693, 8u32, l1692)?;
    vm.set_mapped_i32(g_map, 574usize, l1693)?;
    l1694 = 2228400i64;
    l1695 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1696 = s_i32_0;
    ops::i64_store(vm, 0, l1696, 0u32, l1694)?;
    ops::i64_store(vm, 0, l1696, 8u32, l1695)?;
    vm.set_mapped_i32(g_map, 575usize, l1696)?;
    l1697 = 2228401i64;
    l1698 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1699 = s_i32_0;
    ops::i64_store(vm, 0, l1699, 0u32, l1697)?;
    ops::i64_store(vm, 0, l1699, 8u32, l1698)?;
    vm.set_mapped_i32(g_map, 576usize, l1699)?;
    l1700 = 2228402i64;
    l1701 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1702 = s_i32_0;
    ops::i64_store(vm, 0, l1702, 0u32, l1700)?;
    ops::i64_store(vm, 0, l1702, 8u32, l1701)?;
    vm.set_mapped_i32(g_map, 577usize, l1702)?;
    l1703 = 2228403i64;
    l1704 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1705 = s_i32_0;
    ops::i64_store(vm, 0, l1705, 0u32, l1703)?;
    ops::i64_store(vm, 0, l1705, 8u32, l1704)?;
    vm.set_mapped_i32(g_map, 578usize, l1705)?;
    l1706 = 2228404i64;
    l1707 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1708 = s_i32_0;
    ops::i64_store(vm, 0, l1708, 0u32, l1706)?;
    ops::i64_store(vm, 0, l1708, 8u32, l1707)?;
    vm.set_mapped_i32(g_map, 579usize, l1708)?;
    l1709 = 2228405i64;
    l1710 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1711 = s_i32_0;
    ops::i64_store(vm, 0, l1711, 0u32, l1709)?;
    ops::i64_store(vm, 0, l1711, 8u32, l1710)?;
    vm.set_mapped_i32(g_map, 580usize, l1711)?;
    l1712 = 2228406i64;
    l1713 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1714 = s_i32_0;
    ops::i64_store(vm, 0, l1714, 0u32, l1712)?;
    ops::i64_store(vm, 0, l1714, 8u32, l1713)?;
    vm.set_mapped_i32(g_map, 581usize, l1714)?;
    l1715 = 2228407i64;
    l1716 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1717 = s_i32_0;
    ops::i64_store(vm, 0, l1717, 0u32, l1715)?;
    ops::i64_store(vm, 0, l1717, 8u32, l1716)?;
    vm.set_mapped_i32(g_map, 582usize, l1717)?;
    l1718 = 2228408i64;
    l1719 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1720 = s_i32_0;
    ops::i64_store(vm, 0, l1720, 0u32, l1718)?;
    ops::i64_store(vm, 0, l1720, 8u32, l1719)?;
    vm.set_mapped_i32(g_map, 583usize, l1720)?;
    l1721 = 2228409i64;
    l1722 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1723 = s_i32_0;
    ops::i64_store(vm, 0, l1723, 0u32, l1721)?;
    ops::i64_store(vm, 0, l1723, 8u32, l1722)?;
    vm.set_mapped_i32(g_map, 584usize, l1723)?;
    l1724 = 2228410i64;
    l1725 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1726 = s_i32_0;
    ops::i64_store(vm, 0, l1726, 0u32, l1724)?;
    ops::i64_store(vm, 0, l1726, 8u32, l1725)?;
    vm.set_mapped_i32(g_map, 585usize, l1726)?;
    l1727 = 2228411i64;
    l1728 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l1729 = s_i32_0;
    ops::i64_store(vm, 0, l1729, 0u32, l1727)?;
    ops::i64_store(vm, 0, l1729, 8u32, l1728)?;
    vm.set_mapped_i32(g_map, 586usize, l1729)?;
    l1730 = 2228412i64;
    l1731 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1732 = s_i32_0;
    ops::i64_store(vm, 0, l1732, 0u32, l1730)?;
    ops::i64_store(vm, 0, l1732, 8u32, l1731)?;
    vm.set_mapped_i32(g_map, 587usize, l1732)?;
    l1733 = 2228413i64;
    l1734 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1735 = s_i32_0;
    ops::i64_store(vm, 0, l1735, 0u32, l1733)?;
    ops::i64_store(vm, 0, l1735, 8u32, l1734)?;
    vm.set_mapped_i32(g_map, 588usize, l1735)?;
    l1736 = 2228414i64;
    l1737 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1738 = s_i32_0;
    ops::i64_store(vm, 0, l1738, 0u32, l1736)?;
    ops::i64_store(vm, 0, l1738, 8u32, l1737)?;
    vm.set_mapped_i32(g_map, 589usize, l1738)?;
    l1739 = 2228415i64;
    l1740 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1741 = s_i32_0;
    ops::i64_store(vm, 0, l1741, 0u32, l1739)?;
    ops::i64_store(vm, 0, l1741, 8u32, l1740)?;
    vm.set_mapped_i32(g_map, 590usize, l1741)?;
    l1742 = 2228416i64;
    l1743 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1744 = s_i32_0;
    ops::i64_store(vm, 0, l1744, 0u32, l1742)?;
    ops::i64_store(vm, 0, l1744, 8u32, l1743)?;
    vm.set_mapped_i32(g_map, 591usize, l1744)?;
    l1745 = 2228417i64;
    l1746 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1747 = s_i32_0;
    ops::i64_store(vm, 0, l1747, 0u32, l1745)?;
    ops::i64_store(vm, 0, l1747, 8u32, l1746)?;
    vm.set_mapped_i32(g_map, 592usize, l1747)?;
    l1748 = 2228418i64;
    l1749 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1750 = s_i32_0;
    ops::i64_store(vm, 0, l1750, 0u32, l1748)?;
    ops::i64_store(vm, 0, l1750, 8u32, l1749)?;
    vm.set_mapped_i32(g_map, 593usize, l1750)?;
    l1751 = 2228419i64;
    l1752 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1753 = s_i32_0;
    ops::i64_store(vm, 0, l1753, 0u32, l1751)?;
    ops::i64_store(vm, 0, l1753, 8u32, l1752)?;
    vm.set_mapped_i32(g_map, 594usize, l1753)?;
    l1754 = 2228420i64;
    l1755 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1756 = s_i32_0;
    ops::i64_store(vm, 0, l1756, 0u32, l1754)?;
    ops::i64_store(vm, 0, l1756, 8u32, l1755)?;
    vm.set_mapped_i32(g_map, 595usize, l1756)?;
    l1757 = 2228421i64;
    l1758 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1759 = s_i32_0;
    ops::i64_store(vm, 0, l1759, 0u32, l1757)?;
    ops::i64_store(vm, 0, l1759, 8u32, l1758)?;
    vm.set_mapped_i32(g_map, 596usize, l1759)?;
    l1760 = 2228422i64;
    l1761 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1762 = s_i32_0;
    ops::i64_store(vm, 0, l1762, 0u32, l1760)?;
    ops::i64_store(vm, 0, l1762, 8u32, l1761)?;
    vm.set_mapped_i32(g_map, 597usize, l1762)?;
    l1763 = 2228423i64;
    l1764 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1765 = s_i32_0;
    ops::i64_store(vm, 0, l1765, 0u32, l1763)?;
    ops::i64_store(vm, 0, l1765, 8u32, l1764)?;
    vm.set_mapped_i32(g_map, 598usize, l1765)?;
    l1766 = 2228424i64;
    l1767 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1768 = s_i32_0;
    ops::i64_store(vm, 0, l1768, 0u32, l1766)?;
    ops::i64_store(vm, 0, l1768, 8u32, l1767)?;
    vm.set_mapped_i32(g_map, 599usize, l1768)?;
    l1769 = 2228425i64;
    l1770 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1771 = s_i32_0;
    ops::i64_store(vm, 0, l1771, 0u32, l1769)?;
    ops::i64_store(vm, 0, l1771, 8u32, l1770)?;
    vm.set_mapped_i32(g_map, 600usize, l1771)?;
    l1772 = 2228426i64;
    l1773 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1774 = s_i32_0;
    ops::i64_store(vm, 0, l1774, 0u32, l1772)?;
    ops::i64_store(vm, 0, l1774, 8u32, l1773)?;
    vm.set_mapped_i32(g_map, 601usize, l1774)?;
    l1775 = 2228427i64;
    l1776 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1777 = s_i32_0;
    ops::i64_store(vm, 0, l1777, 0u32, l1775)?;
    ops::i64_store(vm, 0, l1777, 8u32, l1776)?;
    vm.set_mapped_i32(g_map, 602usize, l1777)?;
    l1778 = 2228428i64;
    l1779 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1780 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1780, 0u32, l1778)?;
    ops::i64_store(vm, 0, l1780, 8u32, l1779)?;
    vm.set_mapped_i32(g_map, 603usize, l1780)?;
    l1781 = 2228429i64;
    l1782 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1783 = s_i32_0;
    ops::i64_store(vm, 0, l1783, 0u32, l1781)?;
    ops::i64_store(vm, 0, l1783, 8u32, l1782)?;
    vm.set_mapped_i32(g_map, 604usize, l1783)?;
    l1784 = 2228430i64;
    l1785 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1786 = s_i32_0;
    ops::i64_store(vm, 0, l1786, 0u32, l1784)?;
    ops::i64_store(vm, 0, l1786, 8u32, l1785)?;
    vm.set_mapped_i32(g_map, 605usize, l1786)?;
    l1787 = 2228431i64;
    l1788 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1789 = s_i32_0;
    ops::i64_store(vm, 0, l1789, 0u32, l1787)?;
    ops::i64_store(vm, 0, l1789, 8u32, l1788)?;
    vm.set_mapped_i32(g_map, 606usize, l1789)?;
    l1790 = 2228432i64;
    l1791 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1792 = s_i32_0;
    ops::i64_store(vm, 0, l1792, 0u32, l1790)?;
    ops::i64_store(vm, 0, l1792, 8u32, l1791)?;
    vm.set_mapped_i32(g_map, 607usize, l1792)?;
    l1793 = 2228433i64;
    l1794 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1795 = s_i32_0;
    ops::i64_store(vm, 0, l1795, 0u32, l1793)?;
    ops::i64_store(vm, 0, l1795, 8u32, l1794)?;
    vm.set_mapped_i32(g_map, 608usize, l1795)?;
    l1796 = 2228434i64;
    l1797 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1798 = s_i32_0;
    ops::i64_store(vm, 0, l1798, 0u32, l1796)?;
    ops::i64_store(vm, 0, l1798, 8u32, l1797)?;
    vm.set_mapped_i32(g_map, 609usize, l1798)?;
    l1799 = 2228435i64;
    l1800 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1801 = s_i32_0;
    ops::i64_store(vm, 0, l1801, 0u32, l1799)?;
    ops::i64_store(vm, 0, l1801, 8u32, l1800)?;
    vm.set_mapped_i32(g_map, 610usize, l1801)?;
    l1802 = 2228436i64;
    l1803 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1804 = s_i32_0;
    ops::i64_store(vm, 0, l1804, 0u32, l1802)?;
    ops::i64_store(vm, 0, l1804, 8u32, l1803)?;
    vm.set_mapped_i32(g_map, 611usize, l1804)?;
    l1805 = 2228437i64;
    l1806 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1807 = s_i32_0;
    ops::i64_store(vm, 0, l1807, 0u32, l1805)?;
    ops::i64_store(vm, 0, l1807, 8u32, l1806)?;
    vm.set_mapped_i32(g_map, 612usize, l1807)?;
    l1808 = 2228438i64;
    l1809 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1810 = s_i32_0;
    ops::i64_store(vm, 0, l1810, 0u32, l1808)?;
    ops::i64_store(vm, 0, l1810, 8u32, l1809)?;
    vm.set_mapped_i32(g_map, 613usize, l1810)?;
    l1811 = 2228439i64;
    l1812 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1813 = s_i32_0;
    ops::i64_store(vm, 0, l1813, 0u32, l1811)?;
    ops::i64_store(vm, 0, l1813, 8u32, l1812)?;
    vm.set_mapped_i32(g_map, 614usize, l1813)?;
    l1814 = 2228440i64;
    l1815 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1816 = s_i32_0;
    ops::i64_store(vm, 0, l1816, 0u32, l1814)?;
    ops::i64_store(vm, 0, l1816, 8u32, l1815)?;
    vm.set_mapped_i32(g_map, 615usize, l1816)?;
    l1817 = 2228441i64;
    l1818 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1819 = s_i32_0;
    ops::i64_store(vm, 0, l1819, 0u32, l1817)?;
    ops::i64_store(vm, 0, l1819, 8u32, l1818)?;
    vm.set_mapped_i32(g_map, 616usize, l1819)?;
    l1820 = 2228442i64;
    l1821 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1822 = s_i32_0;
    ops::i64_store(vm, 0, l1822, 0u32, l1820)?;
    ops::i64_store(vm, 0, l1822, 8u32, l1821)?;
    vm.set_mapped_i32(g_map, 617usize, l1822)?;
    l1823 = 2228443i64;
    l1824 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1825 = s_i32_0;
    ops::i64_store(vm, 0, l1825, 0u32, l1823)?;
    ops::i64_store(vm, 0, l1825, 8u32, l1824)?;
    vm.set_mapped_i32(g_map, 618usize, l1825)?;
    l1826 = 2228444i64;
    l1827 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1828 = s_i32_0;
    ops::i64_store(vm, 0, l1828, 0u32, l1826)?;
    ops::i64_store(vm, 0, l1828, 8u32, l1827)?;
    vm.set_mapped_i32(g_map, 619usize, l1828)?;
    l1829 = 2228445i64;
    l1830 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1831 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1831, 0u32, l1829)?;
    ops::i64_store(vm, 0, l1831, 8u32, l1830)?;
    vm.set_mapped_i32(g_map, 620usize, l1831)?;
    l1832 = 2228446i64;
    l1833 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1834 = s_i32_0;
    ops::i64_store(vm, 0, l1834, 0u32, l1832)?;
    ops::i64_store(vm, 0, l1834, 8u32, l1833)?;
    vm.set_mapped_i32(g_map, 621usize, l1834)?;
    l1835 = 2228447i64;
    l1836 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1837 = s_i32_0;
    ops::i64_store(vm, 0, l1837, 0u32, l1835)?;
    ops::i64_store(vm, 0, l1837, 8u32, l1836)?;
    vm.set_mapped_i32(g_map, 622usize, l1837)?;
    l1838 = 2228448i64;
    l1839 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1840 = s_i32_0;
    ops::i64_store(vm, 0, l1840, 0u32, l1838)?;
    ops::i64_store(vm, 0, l1840, 8u32, l1839)?;
    vm.set_mapped_i32(g_map, 623usize, l1840)?;
    l1841 = 2228449i64;
    l1842 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1843 = s_i32_0;
    ops::i64_store(vm, 0, l1843, 0u32, l1841)?;
    ops::i64_store(vm, 0, l1843, 8u32, l1842)?;
    vm.set_mapped_i32(g_map, 624usize, l1843)?;
    l1844 = 2228450i64;
    l1845 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1846 = s_i32_0;
    ops::i64_store(vm, 0, l1846, 0u32, l1844)?;
    ops::i64_store(vm, 0, l1846, 8u32, l1845)?;
    vm.set_mapped_i32(g_map, 625usize, l1846)?;
    l1847 = 2228451i64;
    l1848 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1849 = s_i32_0;
    ops::i64_store(vm, 0, l1849, 0u32, l1847)?;
    ops::i64_store(vm, 0, l1849, 8u32, l1848)?;
    vm.set_mapped_i32(g_map, 626usize, l1849)?;
    l1850 = 2228452i64;
    l1851 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1852 = s_i32_0;
    ops::i64_store(vm, 0, l1852, 0u32, l1850)?;
    ops::i64_store(vm, 0, l1852, 8u32, l1851)?;
    vm.set_mapped_i32(g_map, 627usize, l1852)?;
    l1853 = 2228453i64;
    l1854 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1855 = s_i32_0;
    ops::i64_store(vm, 0, l1855, 0u32, l1853)?;
    ops::i64_store(vm, 0, l1855, 8u32, l1854)?;
    vm.set_mapped_i32(g_map, 628usize, l1855)?;
    l1856 = 2228454i64;
    l1857 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1858 = s_i32_0;
    ops::i64_store(vm, 0, l1858, 0u32, l1856)?;
    ops::i64_store(vm, 0, l1858, 8u32, l1857)?;
    vm.set_mapped_i32(g_map, 629usize, l1858)?;
    l1859 = 2228455i64;
    l1860 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1861 = s_i32_0;
    ops::i64_store(vm, 0, l1861, 0u32, l1859)?;
    ops::i64_store(vm, 0, l1861, 8u32, l1860)?;
    vm.set_mapped_i32(g_map, 630usize, l1861)?;
    l1862 = 2228456i64;
    l1863 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1864 = s_i32_0;
    ops::i64_store(vm, 0, l1864, 0u32, l1862)?;
    ops::i64_store(vm, 0, l1864, 8u32, l1863)?;
    vm.set_mapped_i32(g_map, 631usize, l1864)?;
    l1865 = 2228457i64;
    l1866 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1867 = s_i32_0;
    ops::i64_store(vm, 0, l1867, 0u32, l1865)?;
    ops::i64_store(vm, 0, l1867, 8u32, l1866)?;
    vm.set_mapped_i32(g_map, 632usize, l1867)?;
    l1868 = 2228458i64;
    l1869 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1870 = s_i32_0;
    ops::i64_store(vm, 0, l1870, 0u32, l1868)?;
    ops::i64_store(vm, 0, l1870, 8u32, l1869)?;
    vm.set_mapped_i32(g_map, 633usize, l1870)?;
    l1871 = 2228459i64;
    l1872 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1873 = s_i32_0;
    ops::i64_store(vm, 0, l1873, 0u32, l1871)?;
    ops::i64_store(vm, 0, l1873, 8u32, l1872)?;
    vm.set_mapped_i32(g_map, 634usize, l1873)?;
    l1874 = 2228460i64;
    l1875 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1876 = s_i32_0;
    ops::i64_store(vm, 0, l1876, 0u32, l1874)?;
    ops::i64_store(vm, 0, l1876, 8u32, l1875)?;
    vm.set_mapped_i32(g_map, 635usize, l1876)?;
    l1877 = 2228461i64;
    l1878 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1879 = s_i32_0;
    ops::i64_store(vm, 0, l1879, 0u32, l1877)?;
    ops::i64_store(vm, 0, l1879, 8u32, l1878)?;
    vm.set_mapped_i32(g_map, 636usize, l1879)?;
    l1880 = 2228462i64;
    l1881 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1882 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1882, 0u32, l1880)?;
    ops::i64_store(vm, 0, l1882, 8u32, l1881)?;
    vm.set_mapped_i32(g_map, 637usize, l1882)?;
    l1883 = 2228463i64;
    l1884 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1885 = s_i32_0;
    ops::i64_store(vm, 0, l1885, 0u32, l1883)?;
    ops::i64_store(vm, 0, l1885, 8u32, l1884)?;
    vm.set_mapped_i32(g_map, 638usize, l1885)?;
    l1886 = 2228464i64;
    l1887 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1888 = s_i32_0;
    ops::i64_store(vm, 0, l1888, 0u32, l1886)?;
    ops::i64_store(vm, 0, l1888, 8u32, l1887)?;
    vm.set_mapped_i32(g_map, 639usize, l1888)?;
    l1889 = 2228465i64;
    l1890 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1891 = s_i32_0;
    ops::i64_store(vm, 0, l1891, 0u32, l1889)?;
    ops::i64_store(vm, 0, l1891, 8u32, l1890)?;
    vm.set_mapped_i32(g_map, 640usize, l1891)?;
    l1892 = 2228466i64;
    l1893 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1894 = s_i32_0;
    ops::i64_store(vm, 0, l1894, 0u32, l1892)?;
    ops::i64_store(vm, 0, l1894, 8u32, l1893)?;
    vm.set_mapped_i32(g_map, 641usize, l1894)?;
    l1895 = 2228467i64;
    l1896 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1897 = s_i32_0;
    ops::i64_store(vm, 0, l1897, 0u32, l1895)?;
    ops::i64_store(vm, 0, l1897, 8u32, l1896)?;
    vm.set_mapped_i32(g_map, 642usize, l1897)?;
    l1898 = 2228468i64;
    l1899 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1900 = s_i32_0;
    ops::i64_store(vm, 0, l1900, 0u32, l1898)?;
    ops::i64_store(vm, 0, l1900, 8u32, l1899)?;
    vm.set_mapped_i32(g_map, 643usize, l1900)?;
    l1901 = 2228469i64;
    l1902 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1903 = s_i32_0;
    ops::i64_store(vm, 0, l1903, 0u32, l1901)?;
    ops::i64_store(vm, 0, l1903, 8u32, l1902)?;
    vm.set_mapped_i32(g_map, 644usize, l1903)?;
    l1904 = 2228470i64;
    l1905 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1906 = s_i32_0;
    ops::i64_store(vm, 0, l1906, 0u32, l1904)?;
    ops::i64_store(vm, 0, l1906, 8u32, l1905)?;
    vm.set_mapped_i32(g_map, 645usize, l1906)?;
    l1907 = 2228471i64;
    l1908 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1909 = s_i32_0;
    ops::i64_store(vm, 0, l1909, 0u32, l1907)?;
    ops::i64_store(vm, 0, l1909, 8u32, l1908)?;
    vm.set_mapped_i32(g_map, 646usize, l1909)?;
    l1910 = 2228472i64;
    l1911 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1912 = s_i32_0;
    ops::i64_store(vm, 0, l1912, 0u32, l1910)?;
    ops::i64_store(vm, 0, l1912, 8u32, l1911)?;
    vm.set_mapped_i32(g_map, 647usize, l1912)?;
    l1913 = 2228473i64;
    l1914 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1915 = s_i32_0;
    ops::i64_store(vm, 0, l1915, 0u32, l1913)?;
    ops::i64_store(vm, 0, l1915, 8u32, l1914)?;
    vm.set_mapped_i32(g_map, 648usize, l1915)?;
    l1916 = 2228474i64;
    l1917 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1918 = s_i32_0;
    ops::i64_store(vm, 0, l1918, 0u32, l1916)?;
    ops::i64_store(vm, 0, l1918, 8u32, l1917)?;
    vm.set_mapped_i32(g_map, 649usize, l1918)?;
    l1919 = 2228475i64;
    l1920 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1921 = s_i32_0;
    ops::i64_store(vm, 0, l1921, 0u32, l1919)?;
    ops::i64_store(vm, 0, l1921, 8u32, l1920)?;
    vm.set_mapped_i32(g_map, 650usize, l1921)?;
    l1922 = 2228476i64;
    l1923 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1924 = s_i32_0;
    ops::i64_store(vm, 0, l1924, 0u32, l1922)?;
    ops::i64_store(vm, 0, l1924, 8u32, l1923)?;
    vm.set_mapped_i32(g_map, 651usize, l1924)?;
    l1925 = 2228477i64;
    l1926 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1927 = s_i32_0;
    ops::i64_store(vm, 0, l1927, 0u32, l1925)?;
    ops::i64_store(vm, 0, l1927, 8u32, l1926)?;
    vm.set_mapped_i32(g_map, 652usize, l1927)?;
    l1928 = 2228478i64;
    l1929 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1930 = s_i32_0;
    ops::i64_store(vm, 0, l1930, 0u32, l1928)?;
    ops::i64_store(vm, 0, l1930, 8u32, l1929)?;
    vm.set_mapped_i32(g_map, 653usize, l1930)?;
    l1931 = 2228479i64;
    l1932 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1933 = s_i32_0;
    ops::i64_store(vm, 0, l1933, 0u32, l1931)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1933, 8u32, l1932)?;
    vm.set_mapped_i32(g_map, 654usize, l1933)?;
    l1934 = 2228480i64;
    l1935 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1936 = s_i32_0;
    ops::i64_store(vm, 0, l1936, 0u32, l1934)?;
    ops::i64_store(vm, 0, l1936, 8u32, l1935)?;
    vm.set_mapped_i32(g_map, 655usize, l1936)?;
    l1937 = 2228481i64;
    l1938 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1939 = s_i32_0;
    ops::i64_store(vm, 0, l1939, 0u32, l1937)?;
    ops::i64_store(vm, 0, l1939, 8u32, l1938)?;
    vm.set_mapped_i32(g_map, 656usize, l1939)?;
    l1940 = 2228482i64;
    l1941 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1942 = s_i32_0;
    ops::i64_store(vm, 0, l1942, 0u32, l1940)?;
    ops::i64_store(vm, 0, l1942, 8u32, l1941)?;
    vm.set_mapped_i32(g_map, 657usize, l1942)?;
    l1943 = 2228483i64;
    l1944 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1945 = s_i32_0;
    ops::i64_store(vm, 0, l1945, 0u32, l1943)?;
    ops::i64_store(vm, 0, l1945, 8u32, l1944)?;
    vm.set_mapped_i32(g_map, 658usize, l1945)?;
    l1946 = 2228484i64;
    l1947 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1948 = s_i32_0;
    ops::i64_store(vm, 0, l1948, 0u32, l1946)?;
    ops::i64_store(vm, 0, l1948, 8u32, l1947)?;
    vm.set_mapped_i32(g_map, 659usize, l1948)?;
    l1949 = 2228485i64;
    l1950 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1951 = s_i32_0;
    ops::i64_store(vm, 0, l1951, 0u32, l1949)?;
    ops::i64_store(vm, 0, l1951, 8u32, l1950)?;
    vm.set_mapped_i32(g_map, 660usize, l1951)?;
    l1952 = 2228486i64;
    l1953 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1954 = s_i32_0;
    ops::i64_store(vm, 0, l1954, 0u32, l1952)?;
    ops::i64_store(vm, 0, l1954, 8u32, l1953)?;
    vm.set_mapped_i32(g_map, 661usize, l1954)?;
    l1955 = 2228487i64;
    l1956 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1957 = s_i32_0;
    ops::i64_store(vm, 0, l1957, 0u32, l1955)?;
    ops::i64_store(vm, 0, l1957, 8u32, l1956)?;
    vm.set_mapped_i32(g_map, 662usize, l1957)?;
    l1958 = 2228488i64;
    l1959 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1960 = s_i32_0;
    ops::i64_store(vm, 0, l1960, 0u32, l1958)?;
    ops::i64_store(vm, 0, l1960, 8u32, l1959)?;
    vm.set_mapped_i32(g_map, 663usize, l1960)?;
    l1961 = 2228489i64;
    l1962 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1963 = s_i32_0;
    ops::i64_store(vm, 0, l1963, 0u32, l1961)?;
    ops::i64_store(vm, 0, l1963, 8u32, l1962)?;
    vm.set_mapped_i32(g_map, 664usize, l1963)?;
    l1964 = 2228490i64;
    l1965 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1966 = s_i32_0;
    ops::i64_store(vm, 0, l1966, 0u32, l1964)?;
    ops::i64_store(vm, 0, l1966, 8u32, l1965)?;
    vm.set_mapped_i32(g_map, 665usize, l1966)?;
    l1967 = 2228491i64;
    l1968 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1969 = s_i32_0;
    ops::i64_store(vm, 0, l1969, 0u32, l1967)?;
    ops::i64_store(vm, 0, l1969, 8u32, l1968)?;
    vm.set_mapped_i32(g_map, 666usize, l1969)?;
    l1970 = 2228492i64;
    l1971 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1972 = s_i32_0;
    ops::i64_store(vm, 0, l1972, 0u32, l1970)?;
    ops::i64_store(vm, 0, l1972, 8u32, l1971)?;
    vm.set_mapped_i32(g_map, 667usize, l1972)?;
    l1973 = 2228493i64;
    l1974 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1975 = s_i32_0;
    ops::i64_store(vm, 0, l1975, 0u32, l1973)?;
    ops::i64_store(vm, 0, l1975, 8u32, l1974)?;
    vm.set_mapped_i32(g_map, 668usize, l1975)?;
    l1976 = 2228494i64;
    l1977 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1978 = s_i32_0;
    ops::i64_store(vm, 0, l1978, 0u32, l1976)?;
    ops::i64_store(vm, 0, l1978, 8u32, l1977)?;
    vm.set_mapped_i32(g_map, 669usize, l1978)?;
    l1979 = 2228495i64;
    l1980 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1981 = s_i32_0;
    ops::i64_store(vm, 0, l1981, 0u32, l1979)?;
    ops::i64_store(vm, 0, l1981, 8u32, l1980)?;
    vm.set_mapped_i32(g_map, 670usize, l1981)?;
    l1982 = 2228496i64;
    l1983 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1984 = s_i32_0;
    ops::i64_store(vm, 0, l1984, 0u32, l1982)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l1984, 8u32, l1983)?;
    vm.set_mapped_i32(g_map, 671usize, l1984)?;
    l1985 = 2228497i64;
    l1986 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1987 = s_i32_0;
    ops::i64_store(vm, 0, l1987, 0u32, l1985)?;
    ops::i64_store(vm, 0, l1987, 8u32, l1986)?;
    vm.set_mapped_i32(g_map, 672usize, l1987)?;
    l1988 = 2228498i64;
    l1989 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1990 = s_i32_0;
    ops::i64_store(vm, 0, l1990, 0u32, l1988)?;
    ops::i64_store(vm, 0, l1990, 8u32, l1989)?;
    vm.set_mapped_i32(g_map, 673usize, l1990)?;
    l1991 = 2228499i64;
    l1992 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1993 = s_i32_0;
    ops::i64_store(vm, 0, l1993, 0u32, l1991)?;
    ops::i64_store(vm, 0, l1993, 8u32, l1992)?;
    vm.set_mapped_i32(g_map, 674usize, l1993)?;
    l1994 = 2228500i64;
    l1995 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1996 = s_i32_0;
    ops::i64_store(vm, 0, l1996, 0u32, l1994)?;
    ops::i64_store(vm, 0, l1996, 8u32, l1995)?;
    vm.set_mapped_i32(g_map, 675usize, l1996)?;
    l1997 = 2228501i64;
    l1998 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1999 = s_i32_0;
    ops::i64_store(vm, 0, l1999, 0u32, l1997)?;
    ops::i64_store(vm, 0, l1999, 8u32, l1998)?;
    vm.set_mapped_i32(g_map, 676usize, l1999)?;
    l2000 = 2228502i64;
    l2001 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2002 = s_i32_0;
    ops::i64_store(vm, 0, l2002, 0u32, l2000)?;
    ops::i64_store(vm, 0, l2002, 8u32, l2001)?;
    vm.set_mapped_i32(g_map, 677usize, l2002)?;
    l2003 = 2228503i64;
    l2004 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2005 = s_i32_0;
    ops::i64_store(vm, 0, l2005, 0u32, l2003)?;
    ops::i64_store(vm, 0, l2005, 8u32, l2004)?;
    vm.set_mapped_i32(g_map, 678usize, l2005)?;
    l2006 = 2228504i64;
    l2007 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2008 = s_i32_0;
    ops::i64_store(vm, 0, l2008, 0u32, l2006)?;
    ops::i64_store(vm, 0, l2008, 8u32, l2007)?;
    vm.set_mapped_i32(g_map, 679usize, l2008)?;
    l2009 = 2228505i64;
    l2010 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2011 = s_i32_0;
    ops::i64_store(vm, 0, l2011, 0u32, l2009)?;
    ops::i64_store(vm, 0, l2011, 8u32, l2010)?;
    vm.set_mapped_i32(g_map, 680usize, l2011)?;
    l2012 = 2228506i64;
    l2013 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2014 = s_i32_0;
    ops::i64_store(vm, 0, l2014, 0u32, l2012)?;
    ops::i64_store(vm, 0, l2014, 8u32, l2013)?;
    vm.set_mapped_i32(g_map, 681usize, l2014)?;
    l2015 = 2228507i64;
    l2016 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2017 = s_i32_0;
    ops::i64_store(vm, 0, l2017, 0u32, l2015)?;
    ops::i64_store(vm, 0, l2017, 8u32, l2016)?;
    vm.set_mapped_i32(g_map, 682usize, l2017)?;
    l2018 = 2228508i64;
    l2019 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2020 = s_i32_0;
    ops::i64_store(vm, 0, l2020, 0u32, l2018)?;
    ops::i64_store(vm, 0, l2020, 8u32, l2019)?;
    vm.set_mapped_i32(g_map, 683usize, l2020)?;
    l2021 = 2228509i64;
    l2022 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2023 = s_i32_0;
    ops::i64_store(vm, 0, l2023, 0u32, l2021)?;
    ops::i64_store(vm, 0, l2023, 8u32, l2022)?;
    vm.set_mapped_i32(g_map, 684usize, l2023)?;
    l2024 = 2228510i64;
    l2025 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2026 = s_i32_0;
    ops::i64_store(vm, 0, l2026, 0u32, l2024)?;
    ops::i64_store(vm, 0, l2026, 8u32, l2025)?;
    vm.set_mapped_i32(g_map, 685usize, l2026)?;
    l2027 = 2228511i64;
    l2028 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2029 = s_i32_0;
    ops::i64_store(vm, 0, l2029, 0u32, l2027)?;
    ops::i64_store(vm, 0, l2029, 8u32, l2028)?;
    vm.set_mapped_i32(g_map, 686usize, l2029)?;
    l2030 = 2228512i64;
    l2031 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2032 = s_i32_0;
    ops::i64_store(vm, 0, l2032, 0u32, l2030)?;
    ops::i64_store(vm, 0, l2032, 8u32, l2031)?;
    vm.set_mapped_i32(g_map, 687usize, l2032)?;
    l2033 = 2228513i64;
    l2034 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2035 = s_i32_0;
    ops::i64_store(vm, 0, l2035, 0u32, l2033)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2035, 8u32, l2034)?;
    vm.set_mapped_i32(g_map, 688usize, l2035)?;
    l2036 = 2228514i64;
    l2037 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2038 = s_i32_0;
    ops::i64_store(vm, 0, l2038, 0u32, l2036)?;
    ops::i64_store(vm, 0, l2038, 8u32, l2037)?;
    vm.set_mapped_i32(g_map, 689usize, l2038)?;
    l2039 = 2228515i64;
    l2040 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2041 = s_i32_0;
    ops::i64_store(vm, 0, l2041, 0u32, l2039)?;
    ops::i64_store(vm, 0, l2041, 8u32, l2040)?;
    vm.set_mapped_i32(g_map, 690usize, l2041)?;
    l2042 = 2228516i64;
    l2043 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2044 = s_i32_0;
    ops::i64_store(vm, 0, l2044, 0u32, l2042)?;
    ops::i64_store(vm, 0, l2044, 8u32, l2043)?;
    vm.set_mapped_i32(g_map, 691usize, l2044)?;
    l2045 = 2228517i64;
    l2046 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2047 = s_i32_0;
    ops::i64_store(vm, 0, l2047, 0u32, l2045)?;
    ops::i64_store(vm, 0, l2047, 8u32, l2046)?;
    vm.set_mapped_i32(g_map, 692usize, l2047)?;
    l2048 = 2228518i64;
    l2049 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2050 = s_i32_0;
    ops::i64_store(vm, 0, l2050, 0u32, l2048)?;
    ops::i64_store(vm, 0, l2050, 8u32, l2049)?;
    vm.set_mapped_i32(g_map, 693usize, l2050)?;
    l2051 = 2228519i64;
    l2052 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2053 = s_i32_0;
    ops::i64_store(vm, 0, l2053, 0u32, l2051)?;
    ops::i64_store(vm, 0, l2053, 8u32, l2052)?;
    vm.set_mapped_i32(g_map, 694usize, l2053)?;
    l2054 = 2228520i64;
    l2055 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2056 = s_i32_0;
    ops::i64_store(vm, 0, l2056, 0u32, l2054)?;
    ops::i64_store(vm, 0, l2056, 8u32, l2055)?;
    vm.set_mapped_i32(g_map, 695usize, l2056)?;
    l2057 = 2228521i64;
    l2058 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2059 = s_i32_0;
    ops::i64_store(vm, 0, l2059, 0u32, l2057)?;
    ops::i64_store(vm, 0, l2059, 8u32, l2058)?;
    vm.set_mapped_i32(g_map, 696usize, l2059)?;
    l2060 = 2228522i64;
    l2061 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2062 = s_i32_0;
    ops::i64_store(vm, 0, l2062, 0u32, l2060)?;
    ops::i64_store(vm, 0, l2062, 8u32, l2061)?;
    vm.set_mapped_i32(g_map, 697usize, l2062)?;
    l2063 = 2228523i64;
    l2064 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2065 = s_i32_0;
    ops::i64_store(vm, 0, l2065, 0u32, l2063)?;
    ops::i64_store(vm, 0, l2065, 8u32, l2064)?;
    vm.set_mapped_i32(g_map, 698usize, l2065)?;
    l2066 = 2228524i64;
    l2067 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2068 = s_i32_0;
    ops::i64_store(vm, 0, l2068, 0u32, l2066)?;
    ops::i64_store(vm, 0, l2068, 8u32, l2067)?;
    vm.set_mapped_i32(g_map, 699usize, l2068)?;
    l2069 = 2228525i64;
    l2070 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2071 = s_i32_0;
    ops::i64_store(vm, 0, l2071, 0u32, l2069)?;
    ops::i64_store(vm, 0, l2071, 8u32, l2070)?;
    vm.set_mapped_i32(g_map, 700usize, l2071)?;
    l2072 = 2228526i64;
    l2073 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2074 = s_i32_0;
    ops::i64_store(vm, 0, l2074, 0u32, l2072)?;
    ops::i64_store(vm, 0, l2074, 8u32, l2073)?;
    vm.set_mapped_i32(g_map, 701usize, l2074)?;
    l2075 = 2228527i64;
    l2076 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2077 = s_i32_0;
    ops::i64_store(vm, 0, l2077, 0u32, l2075)?;
    ops::i64_store(vm, 0, l2077, 8u32, l2076)?;
    vm.set_mapped_i32(g_map, 702usize, l2077)?;
    l2078 = 2228528i64;
    l2079 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2080 = s_i32_0;
    ops::i64_store(vm, 0, l2080, 0u32, l2078)?;
    ops::i64_store(vm, 0, l2080, 8u32, l2079)?;
    vm.set_mapped_i32(g_map, 703usize, l2080)?;
    l2081 = 2228529i64;
    l2082 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2083 = s_i32_0;
    ops::i64_store(vm, 0, l2083, 0u32, l2081)?;
    ops::i64_store(vm, 0, l2083, 8u32, l2082)?;
    vm.set_mapped_i32(g_map, 704usize, l2083)?;
    l2084 = 2228530i64;
    l2085 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2086 = s_i32_0;
    ops::i64_store(vm, 0, l2086, 0u32, l2084)?;
    ops::i64_store(vm, 0, l2086, 8u32, l2085)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 705usize, l2086)?;
    l2087 = 2228531i64;
    l2088 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2089 = s_i32_0;
    ops::i64_store(vm, 0, l2089, 0u32, l2087)?;
    ops::i64_store(vm, 0, l2089, 8u32, l2088)?;
    vm.set_mapped_i32(g_map, 706usize, l2089)?;
    l2090 = 2228532i64;
    l2091 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2092 = s_i32_0;
    ops::i64_store(vm, 0, l2092, 0u32, l2090)?;
    ops::i64_store(vm, 0, l2092, 8u32, l2091)?;
    vm.set_mapped_i32(g_map, 707usize, l2092)?;
    l2093 = 2228533i64;
    l2094 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2095 = s_i32_0;
    ops::i64_store(vm, 0, l2095, 0u32, l2093)?;
    ops::i64_store(vm, 0, l2095, 8u32, l2094)?;
    vm.set_mapped_i32(g_map, 708usize, l2095)?;
    l2096 = 2228534i64;
    l2097 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2098 = s_i32_0;
    ops::i64_store(vm, 0, l2098, 0u32, l2096)?;
    ops::i64_store(vm, 0, l2098, 8u32, l2097)?;
    vm.set_mapped_i32(g_map, 709usize, l2098)?;
    l2099 = 2228535i64;
    l2100 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2101 = s_i32_0;
    ops::i64_store(vm, 0, l2101, 0u32, l2099)?;
    ops::i64_store(vm, 0, l2101, 8u32, l2100)?;
    vm.set_mapped_i32(g_map, 710usize, l2101)?;
    l2102 = 2228536i64;
    l2103 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2104 = s_i32_0;
    ops::i64_store(vm, 0, l2104, 0u32, l2102)?;
    ops::i64_store(vm, 0, l2104, 8u32, l2103)?;
    vm.set_mapped_i32(g_map, 711usize, l2104)?;
    l2105 = 2228537i64;
    l2106 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2107 = s_i32_0;
    ops::i64_store(vm, 0, l2107, 0u32, l2105)?;
    ops::i64_store(vm, 0, l2107, 8u32, l2106)?;
    vm.set_mapped_i32(g_map, 712usize, l2107)?;
    l2108 = 2228538i64;
    l2109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2110 = s_i32_0;
    ops::i64_store(vm, 0, l2110, 0u32, l2108)?;
    ops::i64_store(vm, 0, l2110, 8u32, l2109)?;
    vm.set_mapped_i32(g_map, 713usize, l2110)?;
    l2111 = 2228539i64;
    l2112 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2113 = s_i32_0;
    ops::i64_store(vm, 0, l2113, 0u32, l2111)?;
    ops::i64_store(vm, 0, l2113, 8u32, l2112)?;
    vm.set_mapped_i32(g_map, 714usize, l2113)?;
    l2114 = 2228540i64;
    l2115 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2116 = s_i32_0;
    ops::i64_store(vm, 0, l2116, 0u32, l2114)?;
    ops::i64_store(vm, 0, l2116, 8u32, l2115)?;
    vm.set_mapped_i32(g_map, 715usize, l2116)?;
    l2117 = 2228541i64;
    l2118 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2119 = s_i32_0;
    ops::i64_store(vm, 0, l2119, 0u32, l2117)?;
    ops::i64_store(vm, 0, l2119, 8u32, l2118)?;
    vm.set_mapped_i32(g_map, 716usize, l2119)?;
    l2120 = 2228542i64;
    l2121 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2122 = s_i32_0;
    ops::i64_store(vm, 0, l2122, 0u32, l2120)?;
    ops::i64_store(vm, 0, l2122, 8u32, l2121)?;
    vm.set_mapped_i32(g_map, 717usize, l2122)?;
    l2123 = 2228543i64;
    l2124 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2125 = s_i32_0;
    ops::i64_store(vm, 0, l2125, 0u32, l2123)?;
    ops::i64_store(vm, 0, l2125, 8u32, l2124)?;
    vm.set_mapped_i32(g_map, 718usize, l2125)?;
    l2126 = 2228544i64;
    l2127 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2128 = s_i32_0;
    ops::i64_store(vm, 0, l2128, 0u32, l2126)?;
    ops::i64_store(vm, 0, l2128, 8u32, l2127)?;
    vm.set_mapped_i32(g_map, 719usize, l2128)?;
    l2129 = 2228545i64;
    l2130 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2131 = s_i32_0;
    ops::i64_store(vm, 0, l2131, 0u32, l2129)?;
    ops::i64_store(vm, 0, l2131, 8u32, l2130)?;
    vm.set_mapped_i32(g_map, 720usize, l2131)?;
    l2132 = 2228546i64;
    l2133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2134 = s_i32_0;
    ops::i64_store(vm, 0, l2134, 0u32, l2132)?;
    ops::i64_store(vm, 0, l2134, 8u32, l2133)?;
    vm.set_mapped_i32(g_map, 721usize, l2134)?;
    l2135 = 2228547i64;
    l2136 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2137 = s_i32_0;
    ops::i64_store(vm, 0, l2137, 0u32, l2135)?;
    ops::i64_store(vm, 0, l2137, 8u32, l2136)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 722usize, l2137)?;
    l2138 = 2228548i64;
    l2139 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2140 = s_i32_0;
    ops::i64_store(vm, 0, l2140, 0u32, l2138)?;
    ops::i64_store(vm, 0, l2140, 8u32, l2139)?;
    vm.set_mapped_i32(g_map, 723usize, l2140)?;
    l2141 = 2228549i64;
    l2142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2143 = s_i32_0;
    ops::i64_store(vm, 0, l2143, 0u32, l2141)?;
    ops::i64_store(vm, 0, l2143, 8u32, l2142)?;
    vm.set_mapped_i32(g_map, 724usize, l2143)?;
    l2144 = 2228550i64;
    l2145 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2146 = s_i32_0;
    ops::i64_store(vm, 0, l2146, 0u32, l2144)?;
    ops::i64_store(vm, 0, l2146, 8u32, l2145)?;
    vm.set_mapped_i32(g_map, 725usize, l2146)?;
    l2147 = 2228551i64;
    l2148 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2149 = s_i32_0;
    ops::i64_store(vm, 0, l2149, 0u32, l2147)?;
    ops::i64_store(vm, 0, l2149, 8u32, l2148)?;
    vm.set_mapped_i32(g_map, 726usize, l2149)?;
    l2150 = 2228552i64;
    l2151 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2152 = s_i32_0;
    ops::i64_store(vm, 0, l2152, 0u32, l2150)?;
    ops::i64_store(vm, 0, l2152, 8u32, l2151)?;
    vm.set_mapped_i32(g_map, 727usize, l2152)?;
    l2153 = 2228553i64;
    l2154 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2155 = s_i32_0;
    ops::i64_store(vm, 0, l2155, 0u32, l2153)?;
    ops::i64_store(vm, 0, l2155, 8u32, l2154)?;
    vm.set_mapped_i32(g_map, 728usize, l2155)?;
    l2156 = 2228554i64;
    l2157 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2158 = s_i32_0;
    ops::i64_store(vm, 0, l2158, 0u32, l2156)?;
    ops::i64_store(vm, 0, l2158, 8u32, l2157)?;
    vm.set_mapped_i32(g_map, 729usize, l2158)?;
    l2159 = 2228555i64;
    l2160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2161 = s_i32_0;
    ops::i64_store(vm, 0, l2161, 0u32, l2159)?;
    ops::i64_store(vm, 0, l2161, 8u32, l2160)?;
    vm.set_mapped_i32(g_map, 730usize, l2161)?;
    l2162 = 2228556i64;
    l2163 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2164 = s_i32_0;
    ops::i64_store(vm, 0, l2164, 0u32, l2162)?;
    ops::i64_store(vm, 0, l2164, 8u32, l2163)?;
    vm.set_mapped_i32(g_map, 731usize, l2164)?;
    l2165 = 2228557i64;
    l2166 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2167 = s_i32_0;
    ops::i64_store(vm, 0, l2167, 0u32, l2165)?;
    ops::i64_store(vm, 0, l2167, 8u32, l2166)?;
    vm.set_mapped_i32(g_map, 732usize, l2167)?;
    l2168 = 2228558i64;
    l2169 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2170 = s_i32_0;
    ops::i64_store(vm, 0, l2170, 0u32, l2168)?;
    ops::i64_store(vm, 0, l2170, 8u32, l2169)?;
    vm.set_mapped_i32(g_map, 733usize, l2170)?;
    l2171 = 2228559i64;
    l2172 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2173 = s_i32_0;
    ops::i64_store(vm, 0, l2173, 0u32, l2171)?;
    ops::i64_store(vm, 0, l2173, 8u32, l2172)?;
    vm.set_mapped_i32(g_map, 734usize, l2173)?;
    l2174 = 2228560i64;
    l2175 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2176 = s_i32_0;
    ops::i64_store(vm, 0, l2176, 0u32, l2174)?;
    ops::i64_store(vm, 0, l2176, 8u32, l2175)?;
    vm.set_mapped_i32(g_map, 735usize, l2176)?;
    l2177 = 2228561i64;
    l2178 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2179 = s_i32_0;
    ops::i64_store(vm, 0, l2179, 0u32, l2177)?;
    ops::i64_store(vm, 0, l2179, 8u32, l2178)?;
    vm.set_mapped_i32(g_map, 736usize, l2179)?;
    l2180 = 2228562i64;
    l2181 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2182 = s_i32_0;
    ops::i64_store(vm, 0, l2182, 0u32, l2180)?;
    ops::i64_store(vm, 0, l2182, 8u32, l2181)?;
    vm.set_mapped_i32(g_map, 737usize, l2182)?;
    l2183 = 2228563i64;
    l2184 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2185 = s_i32_0;
    ops::i64_store(vm, 0, l2185, 0u32, l2183)?;
    ops::i64_store(vm, 0, l2185, 8u32, l2184)?;
    vm.set_mapped_i32(g_map, 738usize, l2185)?;
    l2186 = 2228564i64;
    l2187 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2188 = s_i32_0;
    ops::i64_store(vm, 0, l2188, 0u32, l2186)?;
    ops::i64_store(vm, 0, l2188, 8u32, l2187)?;
    vm.set_mapped_i32(g_map, 739usize, l2188)?;
    vm.deduct_1(host)?;
    l2189 = 2228565i64;
    l2190 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2191 = s_i32_0;
    ops::i64_store(vm, 0, l2191, 0u32, l2189)?;
    ops::i64_store(vm, 0, l2191, 8u32, l2190)?;
    vm.set_mapped_i32(g_map, 740usize, l2191)?;
    l2192 = 2228566i64;
    l2193 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2194 = s_i32_0;
    ops::i64_store(vm, 0, l2194, 0u32, l2192)?;
    ops::i64_store(vm, 0, l2194, 8u32, l2193)?;
    vm.set_mapped_i32(g_map, 741usize, l2194)?;
    l2195 = 2228567i64;
    l2196 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2197 = s_i32_0;
    ops::i64_store(vm, 0, l2197, 0u32, l2195)?;
    ops::i64_store(vm, 0, l2197, 8u32, l2196)?;
    vm.set_mapped_i32(g_map, 742usize, l2197)?;
    l2198 = 2228568i64;
    l2199 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2200 = s_i32_0;
    ops::i64_store(vm, 0, l2200, 0u32, l2198)?;
    ops::i64_store(vm, 0, l2200, 8u32, l2199)?;
    vm.set_mapped_i32(g_map, 743usize, l2200)?;
    l2201 = 2228569i64;
    l2202 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2203 = s_i32_0;
    ops::i64_store(vm, 0, l2203, 0u32, l2201)?;
    ops::i64_store(vm, 0, l2203, 8u32, l2202)?;
    vm.set_mapped_i32(g_map, 744usize, l2203)?;
    l2204 = 2228570i64;
    l2205 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2206 = s_i32_0;
    ops::i64_store(vm, 0, l2206, 0u32, l2204)?;
    ops::i64_store(vm, 0, l2206, 8u32, l2205)?;
    vm.set_mapped_i32(g_map, 745usize, l2206)?;
    l2207 = 2228571i64;
    l2208 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2209 = s_i32_0;
    ops::i64_store(vm, 0, l2209, 0u32, l2207)?;
    ops::i64_store(vm, 0, l2209, 8u32, l2208)?;
    vm.set_mapped_i32(g_map, 746usize, l2209)?;
    l2210 = 2228572i64;
    l2211 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2212 = s_i32_0;
    ops::i64_store(vm, 0, l2212, 0u32, l2210)?;
    ops::i64_store(vm, 0, l2212, 8u32, l2211)?;
    vm.set_mapped_i32(g_map, 747usize, l2212)?;
    l2213 = 2228573i64;
    l2214 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2215 = s_i32_0;
    ops::i64_store(vm, 0, l2215, 0u32, l2213)?;
    ops::i64_store(vm, 0, l2215, 8u32, l2214)?;
    vm.set_mapped_i32(g_map, 748usize, l2215)?;
    l2216 = 2228574i64;
    l2217 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2218 = s_i32_0;
    ops::i64_store(vm, 0, l2218, 0u32, l2216)?;
    ops::i64_store(vm, 0, l2218, 8u32, l2217)?;
    vm.set_mapped_i32(g_map, 749usize, l2218)?;
    l2219 = 2228575i64;
    l2220 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2221 = s_i32_0;
    ops::i64_store(vm, 0, l2221, 0u32, l2219)?;
    ops::i64_store(vm, 0, l2221, 8u32, l2220)?;
    vm.set_mapped_i32(g_map, 750usize, l2221)?;
    l2222 = 2228576i64;
    l2223 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2224 = s_i32_0;
    ops::i64_store(vm, 0, l2224, 0u32, l2222)?;
    ops::i64_store(vm, 0, l2224, 8u32, l2223)?;
    vm.set_mapped_i32(g_map, 751usize, l2224)?;
    l2225 = 2228577i64;
    l2226 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2227 = s_i32_0;
    ops::i64_store(vm, 0, l2227, 0u32, l2225)?;
    ops::i64_store(vm, 0, l2227, 8u32, l2226)?;
    vm.set_mapped_i32(g_map, 752usize, l2227)?;
    l2228 = 2228578i64;
    l2229 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2230 = s_i32_0;
    ops::i64_store(vm, 0, l2230, 0u32, l2228)?;
    ops::i64_store(vm, 0, l2230, 8u32, l2229)?;
    vm.set_mapped_i32(g_map, 753usize, l2230)?;
    l2231 = 2228579i64;
    l2232 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2233 = s_i32_0;
    ops::i64_store(vm, 0, l2233, 0u32, l2231)?;
    ops::i64_store(vm, 0, l2233, 8u32, l2232)?;
    vm.set_mapped_i32(g_map, 754usize, l2233)?;
    l2234 = 2228580i64;
    l2235 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2236 = s_i32_0;
    ops::i64_store(vm, 0, l2236, 0u32, l2234)?;
    ops::i64_store(vm, 0, l2236, 8u32, l2235)?;
    vm.set_mapped_i32(g_map, 755usize, l2236)?;
    l2237 = 2228581i64;
    l2238 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2239 = s_i32_0;
    ops::i64_store(vm, 0, l2239, 0u32, l2237)?;
    ops::i64_store(vm, 0, l2239, 8u32, l2238)?;
    vm.set_mapped_i32(g_map, 756usize, l2239)?;
    vm.deduct_1(host)?;
    l2240 = 2228582i64;
    l2241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2242 = s_i32_0;
    ops::i64_store(vm, 0, l2242, 0u32, l2240)?;
    ops::i64_store(vm, 0, l2242, 8u32, l2241)?;
    vm.set_mapped_i32(g_map, 757usize, l2242)?;
    l2243 = 2228583i64;
    l2244 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2245 = s_i32_0;
    ops::i64_store(vm, 0, l2245, 0u32, l2243)?;
    ops::i64_store(vm, 0, l2245, 8u32, l2244)?;
    vm.set_mapped_i32(g_map, 758usize, l2245)?;
    l2246 = 2228584i64;
    l2247 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2248 = s_i32_0;
    ops::i64_store(vm, 0, l2248, 0u32, l2246)?;
    ops::i64_store(vm, 0, l2248, 8u32, l2247)?;
    vm.set_mapped_i32(g_map, 759usize, l2248)?;
    l2249 = 2228585i64;
    l2250 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2251 = s_i32_0;
    ops::i64_store(vm, 0, l2251, 0u32, l2249)?;
    ops::i64_store(vm, 0, l2251, 8u32, l2250)?;
    vm.set_mapped_i32(g_map, 760usize, l2251)?;
    l2252 = 2228586i64;
    l2253 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2254 = s_i32_0;
    ops::i64_store(vm, 0, l2254, 0u32, l2252)?;
    ops::i64_store(vm, 0, l2254, 8u32, l2253)?;
    vm.set_mapped_i32(g_map, 761usize, l2254)?;
    l2255 = 2228587i64;
    l2256 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2257 = s_i32_0;
    ops::i64_store(vm, 0, l2257, 0u32, l2255)?;
    ops::i64_store(vm, 0, l2257, 8u32, l2256)?;
    vm.set_mapped_i32(g_map, 762usize, l2257)?;
    l2258 = 2228588i64;
    l2259 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2260 = s_i32_0;
    ops::i64_store(vm, 0, l2260, 0u32, l2258)?;
    ops::i64_store(vm, 0, l2260, 8u32, l2259)?;
    vm.set_mapped_i32(g_map, 763usize, l2260)?;
    l2261 = 2228589i64;
    l2262 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2263 = s_i32_0;
    ops::i64_store(vm, 0, l2263, 0u32, l2261)?;
    ops::i64_store(vm, 0, l2263, 8u32, l2262)?;
    vm.set_mapped_i32(g_map, 764usize, l2263)?;
    l2264 = 2228590i64;
    l2265 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2266 = s_i32_0;
    ops::i64_store(vm, 0, l2266, 0u32, l2264)?;
    ops::i64_store(vm, 0, l2266, 8u32, l2265)?;
    vm.set_mapped_i32(g_map, 765usize, l2266)?;
    l2267 = 2228591i64;
    l2268 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2269 = s_i32_0;
    ops::i64_store(vm, 0, l2269, 0u32, l2267)?;
    ops::i64_store(vm, 0, l2269, 8u32, l2268)?;
    vm.set_mapped_i32(g_map, 766usize, l2269)?;
    l2270 = 2228592i64;
    l2271 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2272 = s_i32_0;
    ops::i64_store(vm, 0, l2272, 0u32, l2270)?;
    ops::i64_store(vm, 0, l2272, 8u32, l2271)?;
    vm.set_mapped_i32(g_map, 767usize, l2272)?;
    l2273 = 2228593i64;
    l2274 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2275 = s_i32_0;
    ops::i64_store(vm, 0, l2275, 0u32, l2273)?;
    ops::i64_store(vm, 0, l2275, 8u32, l2274)?;
    vm.set_mapped_i32(g_map, 768usize, l2275)?;
    l2276 = 2228594i64;
    l2277 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2278 = s_i32_0;
    ops::i64_store(vm, 0, l2278, 0u32, l2276)?;
    ops::i64_store(vm, 0, l2278, 8u32, l2277)?;
    vm.set_mapped_i32(g_map, 769usize, l2278)?;
    l2279 = 2228595i64;
    l2280 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2281 = s_i32_0;
    ops::i64_store(vm, 0, l2281, 0u32, l2279)?;
    ops::i64_store(vm, 0, l2281, 8u32, l2280)?;
    vm.set_mapped_i32(g_map, 770usize, l2281)?;
    l2282 = 2228596i64;
    l2283 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2284 = s_i32_0;
    ops::i64_store(vm, 0, l2284, 0u32, l2282)?;
    ops::i64_store(vm, 0, l2284, 8u32, l2283)?;
    vm.set_mapped_i32(g_map, 771usize, l2284)?;
    l2285 = 2228597i64;
    l2286 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2287 = s_i32_0;
    ops::i64_store(vm, 0, l2287, 0u32, l2285)?;
    ops::i64_store(vm, 0, l2287, 8u32, l2286)?;
    vm.set_mapped_i32(g_map, 772usize, l2287)?;
    l2288 = 2228598i64;
    l2289 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2290 = s_i32_0;
    ops::i64_store(vm, 0, l2290, 0u32, l2288)?;
    ops::i64_store(vm, 0, l2290, 8u32, l2289)?;
    vm.set_mapped_i32(g_map, 773usize, l2290)?;
    l2291 = 2228599i64;
    vm.deduct_1(host)?;
    l2292 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2293 = s_i32_0;
    ops::i64_store(vm, 0, l2293, 0u32, l2291)?;
    ops::i64_store(vm, 0, l2293, 8u32, l2292)?;
    vm.set_mapped_i32(g_map, 774usize, l2293)?;
    l2294 = 2228600i64;
    l2295 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2296 = s_i32_0;
    ops::i64_store(vm, 0, l2296, 0u32, l2294)?;
    ops::i64_store(vm, 0, l2296, 8u32, l2295)?;
    vm.set_mapped_i32(g_map, 775usize, l2296)?;
    l2297 = 2228601i64;
    l2298 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2299 = s_i32_0;
    ops::i64_store(vm, 0, l2299, 0u32, l2297)?;
    ops::i64_store(vm, 0, l2299, 8u32, l2298)?;
    vm.set_mapped_i32(g_map, 776usize, l2299)?;
    l2300 = 2228602i64;
    l2301 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2302 = s_i32_0;
    ops::i64_store(vm, 0, l2302, 0u32, l2300)?;
    ops::i64_store(vm, 0, l2302, 8u32, l2301)?;
    vm.set_mapped_i32(g_map, 777usize, l2302)?;
    l2303 = 2228603i64;
    l2304 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2305 = s_i32_0;
    ops::i64_store(vm, 0, l2305, 0u32, l2303)?;
    ops::i64_store(vm, 0, l2305, 8u32, l2304)?;
    vm.set_mapped_i32(g_map, 778usize, l2305)?;
    l2306 = 2228604i64;
    l2307 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2308 = s_i32_0;
    ops::i64_store(vm, 0, l2308, 0u32, l2306)?;
    ops::i64_store(vm, 0, l2308, 8u32, l2307)?;
    vm.set_mapped_i32(g_map, 779usize, l2308)?;
    l2309 = 2228605i64;
    l2310 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2311 = s_i32_0;
    ops::i64_store(vm, 0, l2311, 0u32, l2309)?;
    ops::i64_store(vm, 0, l2311, 8u32, l2310)?;
    vm.set_mapped_i32(g_map, 780usize, l2311)?;
    l2312 = 2228606i64;
    l2313 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2314 = s_i32_0;
    ops::i64_store(vm, 0, l2314, 0u32, l2312)?;
    ops::i64_store(vm, 0, l2314, 8u32, l2313)?;
    vm.set_mapped_i32(g_map, 781usize, l2314)?;
    l2315 = 2228607i64;
    l2316 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2317 = s_i32_0;
    ops::i64_store(vm, 0, l2317, 0u32, l2315)?;
    ops::i64_store(vm, 0, l2317, 8u32, l2316)?;
    vm.set_mapped_i32(g_map, 782usize, l2317)?;
    l2318 = 2228608i64;
    l2319 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2320 = s_i32_0;
    ops::i64_store(vm, 0, l2320, 0u32, l2318)?;
    ops::i64_store(vm, 0, l2320, 8u32, l2319)?;
    vm.set_mapped_i32(g_map, 783usize, l2320)?;
    l2321 = 2228609i64;
    l2322 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2323 = s_i32_0;
    ops::i64_store(vm, 0, l2323, 0u32, l2321)?;
    ops::i64_store(vm, 0, l2323, 8u32, l2322)?;
    vm.set_mapped_i32(g_map, 784usize, l2323)?;
    l2324 = 2228610i64;
    l2325 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2326 = s_i32_0;
    ops::i64_store(vm, 0, l2326, 0u32, l2324)?;
    ops::i64_store(vm, 0, l2326, 8u32, l2325)?;
    vm.set_mapped_i32(g_map, 785usize, l2326)?;
    l2327 = 2228611i64;
    l2328 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2329 = s_i32_0;
    ops::i64_store(vm, 0, l2329, 0u32, l2327)?;
    ops::i64_store(vm, 0, l2329, 8u32, l2328)?;
    vm.set_mapped_i32(g_map, 786usize, l2329)?;
    l2330 = 2228612i64;
    l2331 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2332 = s_i32_0;
    ops::i64_store(vm, 0, l2332, 0u32, l2330)?;
    ops::i64_store(vm, 0, l2332, 8u32, l2331)?;
    vm.set_mapped_i32(g_map, 787usize, l2332)?;
    l2333 = 2228613i64;
    l2334 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2335 = s_i32_0;
    ops::i64_store(vm, 0, l2335, 0u32, l2333)?;
    ops::i64_store(vm, 0, l2335, 8u32, l2334)?;
    vm.set_mapped_i32(g_map, 788usize, l2335)?;
    l2336 = 2228614i64;
    l2337 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2338 = s_i32_0;
    ops::i64_store(vm, 0, l2338, 0u32, l2336)?;
    ops::i64_store(vm, 0, l2338, 8u32, l2337)?;
    vm.set_mapped_i32(g_map, 789usize, l2338)?;
    l2339 = 2228615i64;
    l2340 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2341 = s_i32_0;
    ops::i64_store(vm, 0, l2341, 0u32, l2339)?;
    ops::i64_store(vm, 0, l2341, 8u32, l2340)?;
    vm.set_mapped_i32(g_map, 790usize, l2341)?;
    l2342 = 2228616i64;
    vm.deduct_1(host)?;
    l2343 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2344 = s_i32_0;
    ops::i64_store(vm, 0, l2344, 0u32, l2342)?;
    ops::i64_store(vm, 0, l2344, 8u32, l2343)?;
    vm.set_mapped_i32(g_map, 791usize, l2344)?;
    l2345 = 2228617i64;
    l2346 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2347 = s_i32_0;
    ops::i64_store(vm, 0, l2347, 0u32, l2345)?;
    ops::i64_store(vm, 0, l2347, 8u32, l2346)?;
    vm.set_mapped_i32(g_map, 792usize, l2347)?;
    l2348 = 2228618i64;
    l2349 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2350 = s_i32_0;
    ops::i64_store(vm, 0, l2350, 0u32, l2348)?;
    ops::i64_store(vm, 0, l2350, 8u32, l2349)?;
    vm.set_mapped_i32(g_map, 793usize, l2350)?;
    l2351 = 2228619i64;
    l2352 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2353 = s_i32_0;
    ops::i64_store(vm, 0, l2353, 0u32, l2351)?;
    ops::i64_store(vm, 0, l2353, 8u32, l2352)?;
    vm.set_mapped_i32(g_map, 794usize, l2353)?;
    l2354 = 2228620i64;
    l2355 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2356 = s_i32_0;
    ops::i64_store(vm, 0, l2356, 0u32, l2354)?;
    ops::i64_store(vm, 0, l2356, 8u32, l2355)?;
    vm.set_mapped_i32(g_map, 795usize, l2356)?;
    l2357 = 2228621i64;
    l2358 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2359 = s_i32_0;
    ops::i64_store(vm, 0, l2359, 0u32, l2357)?;
    ops::i64_store(vm, 0, l2359, 8u32, l2358)?;
    vm.set_mapped_i32(g_map, 796usize, l2359)?;
    l2360 = 2228622i64;
    l2361 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2362 = s_i32_0;
    ops::i64_store(vm, 0, l2362, 0u32, l2360)?;
    ops::i64_store(vm, 0, l2362, 8u32, l2361)?;
    vm.set_mapped_i32(g_map, 797usize, l2362)?;
    l2363 = 2228623i64;
    l2364 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2365 = s_i32_0;
    ops::i64_store(vm, 0, l2365, 0u32, l2363)?;
    ops::i64_store(vm, 0, l2365, 8u32, l2364)?;
    vm.set_mapped_i32(g_map, 798usize, l2365)?;
    l2366 = 2228624i64;
    l2367 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2368 = s_i32_0;
    ops::i64_store(vm, 0, l2368, 0u32, l2366)?;
    ops::i64_store(vm, 0, l2368, 8u32, l2367)?;
    vm.set_mapped_i32(g_map, 799usize, l2368)?;
    l2369 = 2228625i64;
    l2370 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2371 = s_i32_0;
    ops::i64_store(vm, 0, l2371, 0u32, l2369)?;
    ops::i64_store(vm, 0, l2371, 8u32, l2370)?;
    vm.set_mapped_i32(g_map, 800usize, l2371)?;
    l2372 = 2228626i64;
    l2373 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2374 = s_i32_0;
    ops::i64_store(vm, 0, l2374, 0u32, l2372)?;
    ops::i64_store(vm, 0, l2374, 8u32, l2373)?;
    vm.set_mapped_i32(g_map, 801usize, l2374)?;
    l2375 = 2228627i64;
    l2376 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2377 = s_i32_0;
    ops::i64_store(vm, 0, l2377, 0u32, l2375)?;
    ops::i64_store(vm, 0, l2377, 8u32, l2376)?;
    vm.set_mapped_i32(g_map, 802usize, l2377)?;
    l2378 = 2228628i64;
    l2379 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2380 = s_i32_0;
    ops::i64_store(vm, 0, l2380, 0u32, l2378)?;
    ops::i64_store(vm, 0, l2380, 8u32, l2379)?;
    vm.set_mapped_i32(g_map, 803usize, l2380)?;
    l2381 = 2228629i64;
    l2382 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2383 = s_i32_0;
    ops::i64_store(vm, 0, l2383, 0u32, l2381)?;
    ops::i64_store(vm, 0, l2383, 8u32, l2382)?;
    vm.set_mapped_i32(g_map, 804usize, l2383)?;
    l2384 = 2228630i64;
    l2385 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2386 = s_i32_0;
    ops::i64_store(vm, 0, l2386, 0u32, l2384)?;
    ops::i64_store(vm, 0, l2386, 8u32, l2385)?;
    vm.set_mapped_i32(g_map, 805usize, l2386)?;
    l2387 = 2228631i64;
    l2388 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2389 = s_i32_0;
    ops::i64_store(vm, 0, l2389, 0u32, l2387)?;
    ops::i64_store(vm, 0, l2389, 8u32, l2388)?;
    vm.set_mapped_i32(g_map, 806usize, l2389)?;
    l2390 = 2228632i64;
    l2391 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2392 = s_i32_0;
    ops::i64_store(vm, 0, l2392, 0u32, l2390)?;
    ops::i64_store(vm, 0, l2392, 8u32, l2391)?;
    vm.set_mapped_i32(g_map, 807usize, l2392)?;
    l2393 = 2228633i64;
    l2394 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2395 = s_i32_0;
    ops::i64_store(vm, 0, l2395, 0u32, l2393)?;
    ops::i64_store(vm, 0, l2395, 8u32, l2394)?;
    vm.set_mapped_i32(g_map, 808usize, l2395)?;
    l2396 = 2228634i64;
    l2397 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2398 = s_i32_0;
    ops::i64_store(vm, 0, l2398, 0u32, l2396)?;
    ops::i64_store(vm, 0, l2398, 8u32, l2397)?;
    vm.set_mapped_i32(g_map, 809usize, l2398)?;
    l2399 = 2228635i64;
    l2400 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2401 = s_i32_0;
    ops::i64_store(vm, 0, l2401, 0u32, l2399)?;
    ops::i64_store(vm, 0, l2401, 8u32, l2400)?;
    vm.set_mapped_i32(g_map, 810usize, l2401)?;
    l2402 = 2228636i64;
    l2403 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2404 = s_i32_0;
    ops::i64_store(vm, 0, l2404, 0u32, l2402)?;
    ops::i64_store(vm, 0, l2404, 8u32, l2403)?;
    vm.set_mapped_i32(g_map, 811usize, l2404)?;
    l2405 = 2228637i64;
    l2406 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2407 = s_i32_0;
    ops::i64_store(vm, 0, l2407, 0u32, l2405)?;
    ops::i64_store(vm, 0, l2407, 8u32, l2406)?;
    vm.set_mapped_i32(g_map, 812usize, l2407)?;
    l2408 = 2228638i64;
    l2409 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2410 = s_i32_0;
    ops::i64_store(vm, 0, l2410, 0u32, l2408)?;
    ops::i64_store(vm, 0, l2410, 8u32, l2409)?;
    vm.set_mapped_i32(g_map, 813usize, l2410)?;
    l2411 = 2228639i64;
    l2412 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2413 = s_i32_0;
    ops::i64_store(vm, 0, l2413, 0u32, l2411)?;
    ops::i64_store(vm, 0, l2413, 8u32, l2412)?;
    vm.set_mapped_i32(g_map, 814usize, l2413)?;
    l2414 = 2228640i64;
    l2415 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2416 = s_i32_0;
    ops::i64_store(vm, 0, l2416, 0u32, l2414)?;
    ops::i64_store(vm, 0, l2416, 8u32, l2415)?;
    vm.set_mapped_i32(g_map, 815usize, l2416)?;
    l2417 = 2228641i64;
    l2418 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2419 = s_i32_0;
    ops::i64_store(vm, 0, l2419, 0u32, l2417)?;
    ops::i64_store(vm, 0, l2419, 8u32, l2418)?;
    vm.set_mapped_i32(g_map, 816usize, l2419)?;
    l2420 = 2228642i64;
    l2421 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2422 = s_i32_0;
    ops::i64_store(vm, 0, l2422, 0u32, l2420)?;
    ops::i64_store(vm, 0, l2422, 8u32, l2421)?;
    vm.set_mapped_i32(g_map, 817usize, l2422)?;
    l2423 = 2228643i64;
    l2424 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2425 = s_i32_0;
    ops::i64_store(vm, 0, l2425, 0u32, l2423)?;
    ops::i64_store(vm, 0, l2425, 8u32, l2424)?;
    vm.set_mapped_i32(g_map, 818usize, l2425)?;
    l2426 = 2228644i64;
    l2427 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2428 = s_i32_0;
    ops::i64_store(vm, 0, l2428, 0u32, l2426)?;
    ops::i64_store(vm, 0, l2428, 8u32, l2427)?;
    vm.set_mapped_i32(g_map, 819usize, l2428)?;
    l2429 = 2228645i64;
    l2430 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2431 = s_i32_0;
    ops::i64_store(vm, 0, l2431, 0u32, l2429)?;
    ops::i64_store(vm, 0, l2431, 8u32, l2430)?;
    vm.set_mapped_i32(g_map, 820usize, l2431)?;
    l2432 = 2228646i64;
    l2433 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2434 = s_i32_0;
    ops::i64_store(vm, 0, l2434, 0u32, l2432)?;
    ops::i64_store(vm, 0, l2434, 8u32, l2433)?;
    vm.set_mapped_i32(g_map, 821usize, l2434)?;
    l2435 = 2228647i64;
    l2436 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2437 = s_i32_0;
    ops::i64_store(vm, 0, l2437, 0u32, l2435)?;
    ops::i64_store(vm, 0, l2437, 8u32, l2436)?;
    vm.set_mapped_i32(g_map, 822usize, l2437)?;
    l2438 = 2228648i64;
    l2439 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2440 = s_i32_0;
    ops::i64_store(vm, 0, l2440, 0u32, l2438)?;
    ops::i64_store(vm, 0, l2440, 8u32, l2439)?;
    vm.set_mapped_i32(g_map, 823usize, l2440)?;
    l2441 = 2228649i64;
    l2442 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2443 = s_i32_0;
    ops::i64_store(vm, 0, l2443, 0u32, l2441)?;
    ops::i64_store(vm, 0, l2443, 8u32, l2442)?;
    vm.set_mapped_i32(g_map, 824usize, l2443)?;
    l2444 = 2228650i64;
    l2445 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2446 = s_i32_0;
    ops::i64_store(vm, 0, l2446, 0u32, l2444)?;
    ops::i64_store(vm, 0, l2446, 8u32, l2445)?;
    vm.set_mapped_i32(g_map, 825usize, l2446)?;
    l2447 = 2228651i64;
    l2448 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2449 = s_i32_0;
    ops::i64_store(vm, 0, l2449, 0u32, l2447)?;
    ops::i64_store(vm, 0, l2449, 8u32, l2448)?;
    vm.set_mapped_i32(g_map, 826usize, l2449)?;
    l2450 = 2228652i64;
    l2451 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2452 = s_i32_0;
    ops::i64_store(vm, 0, l2452, 0u32, l2450)?;
    ops::i64_store(vm, 0, l2452, 8u32, l2451)?;
    vm.set_mapped_i32(g_map, 827usize, l2452)?;
    l2453 = 2228653i64;
    l2454 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2455 = s_i32_0;
    ops::i64_store(vm, 0, l2455, 0u32, l2453)?;
    ops::i64_store(vm, 0, l2455, 8u32, l2454)?;
    vm.set_mapped_i32(g_map, 828usize, l2455)?;
    l2456 = 2228654i64;
    l2457 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2458 = s_i32_0;
    ops::i64_store(vm, 0, l2458, 0u32, l2456)?;
    ops::i64_store(vm, 0, l2458, 8u32, l2457)?;
    vm.set_mapped_i32(g_map, 829usize, l2458)?;
    l2459 = 2228655i64;
    l2460 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2461 = s_i32_0;
    ops::i64_store(vm, 0, l2461, 0u32, l2459)?;
    ops::i64_store(vm, 0, l2461, 8u32, l2460)?;
    vm.set_mapped_i32(g_map, 830usize, l2461)?;
    l2462 = 2228656i64;
    l2463 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2464 = s_i32_0;
    ops::i64_store(vm, 0, l2464, 0u32, l2462)?;
    ops::i64_store(vm, 0, l2464, 8u32, l2463)?;
    vm.set_mapped_i32(g_map, 831usize, l2464)?;
    l2465 = 2228657i64;
    l2466 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2467 = s_i32_0;
    ops::i64_store(vm, 0, l2467, 0u32, l2465)?;
    ops::i64_store(vm, 0, l2467, 8u32, l2466)?;
    vm.set_mapped_i32(g_map, 832usize, l2467)?;
    l2468 = 2228658i64;
    l2469 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2470 = s_i32_0;
    ops::i64_store(vm, 0, l2470, 0u32, l2468)?;
    ops::i64_store(vm, 0, l2470, 8u32, l2469)?;
    vm.set_mapped_i32(g_map, 833usize, l2470)?;
    l2471 = 2228659i64;
    l2472 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2473 = s_i32_0;
    ops::i64_store(vm, 0, l2473, 0u32, l2471)?;
    ops::i64_store(vm, 0, l2473, 8u32, l2472)?;
    vm.set_mapped_i32(g_map, 834usize, l2473)?;
    l2474 = 2228660i64;
    l2475 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2476 = s_i32_0;
    ops::i64_store(vm, 0, l2476, 0u32, l2474)?;
    ops::i64_store(vm, 0, l2476, 8u32, l2475)?;
    vm.set_mapped_i32(g_map, 835usize, l2476)?;
    l2477 = 2228661i64;
    l2478 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2479 = s_i32_0;
    ops::i64_store(vm, 0, l2479, 0u32, l2477)?;
    ops::i64_store(vm, 0, l2479, 8u32, l2478)?;
    vm.set_mapped_i32(g_map, 836usize, l2479)?;
    l2480 = 2228662i64;
    l2481 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2482 = s_i32_0;
    ops::i64_store(vm, 0, l2482, 0u32, l2480)?;
    ops::i64_store(vm, 0, l2482, 8u32, l2481)?;
    vm.set_mapped_i32(g_map, 837usize, l2482)?;
    l2483 = 2228663i64;
    l2484 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2485 = s_i32_0;
    ops::i64_store(vm, 0, l2485, 0u32, l2483)?;
    ops::i64_store(vm, 0, l2485, 8u32, l2484)?;
    vm.set_mapped_i32(g_map, 838usize, l2485)?;
    l2486 = 2228664i64;
    l2487 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2488 = s_i32_0;
    ops::i64_store(vm, 0, l2488, 0u32, l2486)?;
    ops::i64_store(vm, 0, l2488, 8u32, l2487)?;
    vm.set_mapped_i32(g_map, 839usize, l2488)?;
    l2489 = 2228665i64;
    l2490 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2491 = s_i32_0;
    ops::i64_store(vm, 0, l2491, 0u32, l2489)?;
    ops::i64_store(vm, 0, l2491, 8u32, l2490)?;
    vm.set_mapped_i32(g_map, 840usize, l2491)?;
    l2492 = 2228666i64;
    l2493 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2494 = s_i32_0;
    ops::i64_store(vm, 0, l2494, 0u32, l2492)?;
    ops::i64_store(vm, 0, l2494, 8u32, l2493)?;
    vm.set_mapped_i32(g_map, 841usize, l2494)?;
    l2495 = 2228667i64;
    l2496 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l2497 = s_i32_0;
    ops::i64_store(vm, 0, l2497, 0u32, l2495)?;
    ops::i64_store(vm, 0, l2497, 8u32, l2496)?;
    vm.set_mapped_i32(g_map, 842usize, l2497)?;
    l2498 = 2228668i64;
    l2499 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2500 = s_i32_0;
    ops::i64_store(vm, 0, l2500, 0u32, l2498)?;
    ops::i64_store(vm, 0, l2500, 8u32, l2499)?;
    vm.set_mapped_i32(g_map, 843usize, l2500)?;
    l2501 = 2228669i64;
    l2502 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2503 = s_i32_0;
    ops::i64_store(vm, 0, l2503, 0u32, l2501)?;
    ops::i64_store(vm, 0, l2503, 8u32, l2502)?;
    vm.set_mapped_i32(g_map, 844usize, l2503)?;
    l2504 = 2228670i64;
    l2505 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2506 = s_i32_0;
    ops::i64_store(vm, 0, l2506, 0u32, l2504)?;
    ops::i64_store(vm, 0, l2506, 8u32, l2505)?;
    vm.set_mapped_i32(g_map, 845usize, l2506)?;
    l2507 = 2228671i64;
    l2508 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2509 = s_i32_0;
    ops::i64_store(vm, 0, l2509, 0u32, l2507)?;
    ops::i64_store(vm, 0, l2509, 8u32, l2508)?;
    vm.set_mapped_i32(g_map, 846usize, l2509)?;
    l2510 = 2228672i64;
    l2511 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2512 = s_i32_0;
    ops::i64_store(vm, 0, l2512, 0u32, l2510)?;
    ops::i64_store(vm, 0, l2512, 8u32, l2511)?;
    vm.set_mapped_i32(g_map, 847usize, l2512)?;
    l2513 = 2228673i64;
    l2514 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2515 = s_i32_0;
    ops::i64_store(vm, 0, l2515, 0u32, l2513)?;
    ops::i64_store(vm, 0, l2515, 8u32, l2514)?;
    vm.set_mapped_i32(g_map, 848usize, l2515)?;
    l2516 = 2228674i64;
    l2517 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2518 = s_i32_0;
    ops::i64_store(vm, 0, l2518, 0u32, l2516)?;
    ops::i64_store(vm, 0, l2518, 8u32, l2517)?;
    vm.set_mapped_i32(g_map, 849usize, l2518)?;
    l2519 = 2228675i64;
    l2520 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2521 = s_i32_0;
    ops::i64_store(vm, 0, l2521, 0u32, l2519)?;
    ops::i64_store(vm, 0, l2521, 8u32, l2520)?;
    vm.set_mapped_i32(g_map, 850usize, l2521)?;
    l2522 = 2228676i64;
    l2523 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2524 = s_i32_0;
    ops::i64_store(vm, 0, l2524, 0u32, l2522)?;
    ops::i64_store(vm, 0, l2524, 8u32, l2523)?;
    vm.set_mapped_i32(g_map, 851usize, l2524)?;
    l2525 = 2228677i64;
    l2526 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2527 = s_i32_0;
    ops::i64_store(vm, 0, l2527, 0u32, l2525)?;
    ops::i64_store(vm, 0, l2527, 8u32, l2526)?;
    vm.set_mapped_i32(g_map, 852usize, l2527)?;
    l2528 = 2228678i64;
    l2529 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2530 = s_i32_0;
    ops::i64_store(vm, 0, l2530, 0u32, l2528)?;
    ops::i64_store(vm, 0, l2530, 8u32, l2529)?;
    vm.set_mapped_i32(g_map, 853usize, l2530)?;
    l2531 = 2228679i64;
    l2532 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2533 = s_i32_0;
    ops::i64_store(vm, 0, l2533, 0u32, l2531)?;
    ops::i64_store(vm, 0, l2533, 8u32, l2532)?;
    vm.set_mapped_i32(g_map, 854usize, l2533)?;
    l2534 = 2228680i64;
    l2535 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2536 = s_i32_0;
    ops::i64_store(vm, 0, l2536, 0u32, l2534)?;
    ops::i64_store(vm, 0, l2536, 8u32, l2535)?;
    vm.set_mapped_i32(g_map, 855usize, l2536)?;
    l2537 = 2228681i64;
    l2538 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2539 = s_i32_0;
    ops::i64_store(vm, 0, l2539, 0u32, l2537)?;
    ops::i64_store(vm, 0, l2539, 8u32, l2538)?;
    vm.set_mapped_i32(g_map, 856usize, l2539)?;
    l2540 = 2228682i64;
    l2541 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2542 = s_i32_0;
    ops::i64_store(vm, 0, l2542, 0u32, l2540)?;
    ops::i64_store(vm, 0, l2542, 8u32, l2541)?;
    vm.set_mapped_i32(g_map, 857usize, l2542)?;
    l2543 = 2228683i64;
    l2544 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2545 = s_i32_0;
    ops::i64_store(vm, 0, l2545, 0u32, l2543)?;
    ops::i64_store(vm, 0, l2545, 8u32, l2544)?;
    vm.set_mapped_i32(g_map, 858usize, l2545)?;
    l2546 = 2228684i64;
    l2547 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2548 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2548, 0u32, l2546)?;
    ops::i64_store(vm, 0, l2548, 8u32, l2547)?;
    vm.set_mapped_i32(g_map, 859usize, l2548)?;
    l2549 = 2228685i64;
    l2550 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2551 = s_i32_0;
    ops::i64_store(vm, 0, l2551, 0u32, l2549)?;
    ops::i64_store(vm, 0, l2551, 8u32, l2550)?;
    vm.set_mapped_i32(g_map, 860usize, l2551)?;
    l2552 = 2228686i64;
    l2553 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2554 = s_i32_0;
    ops::i64_store(vm, 0, l2554, 0u32, l2552)?;
    ops::i64_store(vm, 0, l2554, 8u32, l2553)?;
    vm.set_mapped_i32(g_map, 861usize, l2554)?;
    l2555 = 2228687i64;
    l2556 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2557 = s_i32_0;
    ops::i64_store(vm, 0, l2557, 0u32, l2555)?;
    ops::i64_store(vm, 0, l2557, 8u32, l2556)?;
    vm.set_mapped_i32(g_map, 862usize, l2557)?;
    l2558 = 2228688i64;
    l2559 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2560 = s_i32_0;
    ops::i64_store(vm, 0, l2560, 0u32, l2558)?;
    ops::i64_store(vm, 0, l2560, 8u32, l2559)?;
    vm.set_mapped_i32(g_map, 863usize, l2560)?;
    l2561 = 2228689i64;
    l2562 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2563 = s_i32_0;
    ops::i64_store(vm, 0, l2563, 0u32, l2561)?;
    ops::i64_store(vm, 0, l2563, 8u32, l2562)?;
    vm.set_mapped_i32(g_map, 864usize, l2563)?;
    l2564 = 2228690i64;
    l2565 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2566 = s_i32_0;
    ops::i64_store(vm, 0, l2566, 0u32, l2564)?;
    ops::i64_store(vm, 0, l2566, 8u32, l2565)?;
    vm.set_mapped_i32(g_map, 865usize, l2566)?;
    l2567 = 2228691i64;
    l2568 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2569 = s_i32_0;
    ops::i64_store(vm, 0, l2569, 0u32, l2567)?;
    ops::i64_store(vm, 0, l2569, 8u32, l2568)?;
    vm.set_mapped_i32(g_map, 866usize, l2569)?;
    l2570 = 2228692i64;
    l2571 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2572 = s_i32_0;
    ops::i64_store(vm, 0, l2572, 0u32, l2570)?;
    ops::i64_store(vm, 0, l2572, 8u32, l2571)?;
    vm.set_mapped_i32(g_map, 867usize, l2572)?;
    l2573 = 2228693i64;
    l2574 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2575 = s_i32_0;
    ops::i64_store(vm, 0, l2575, 0u32, l2573)?;
    ops::i64_store(vm, 0, l2575, 8u32, l2574)?;
    vm.set_mapped_i32(g_map, 868usize, l2575)?;
    l2576 = 2228694i64;
    l2577 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2578 = s_i32_0;
    ops::i64_store(vm, 0, l2578, 0u32, l2576)?;
    ops::i64_store(vm, 0, l2578, 8u32, l2577)?;
    vm.set_mapped_i32(g_map, 869usize, l2578)?;
    l2579 = 2228695i64;
    l2580 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2581 = s_i32_0;
    ops::i64_store(vm, 0, l2581, 0u32, l2579)?;
    ops::i64_store(vm, 0, l2581, 8u32, l2580)?;
    vm.set_mapped_i32(g_map, 870usize, l2581)?;
    l2582 = 2228696i64;
    l2583 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2584 = s_i32_0;
    ops::i64_store(vm, 0, l2584, 0u32, l2582)?;
    ops::i64_store(vm, 0, l2584, 8u32, l2583)?;
    vm.set_mapped_i32(g_map, 871usize, l2584)?;
    l2585 = 2228697i64;
    l2586 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2587 = s_i32_0;
    ops::i64_store(vm, 0, l2587, 0u32, l2585)?;
    ops::i64_store(vm, 0, l2587, 8u32, l2586)?;
    vm.set_mapped_i32(g_map, 872usize, l2587)?;
    l2588 = 2228698i64;
    l2589 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2590 = s_i32_0;
    ops::i64_store(vm, 0, l2590, 0u32, l2588)?;
    ops::i64_store(vm, 0, l2590, 8u32, l2589)?;
    vm.set_mapped_i32(g_map, 873usize, l2590)?;
    l2591 = 2228699i64;
    l2592 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2593 = s_i32_0;
    ops::i64_store(vm, 0, l2593, 0u32, l2591)?;
    ops::i64_store(vm, 0, l2593, 8u32, l2592)?;
    vm.set_mapped_i32(g_map, 874usize, l2593)?;
    l2594 = 2228700i64;
    l2595 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2596 = s_i32_0;
    ops::i64_store(vm, 0, l2596, 0u32, l2594)?;
    ops::i64_store(vm, 0, l2596, 8u32, l2595)?;
    vm.set_mapped_i32(g_map, 875usize, l2596)?;
    l2597 = 2228701i64;
    l2598 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2599 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2599, 0u32, l2597)?;
    ops::i64_store(vm, 0, l2599, 8u32, l2598)?;
    vm.set_mapped_i32(g_map, 876usize, l2599)?;
    l2600 = 2228702i64;
    l2601 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2602 = s_i32_0;
    ops::i64_store(vm, 0, l2602, 0u32, l2600)?;
    ops::i64_store(vm, 0, l2602, 8u32, l2601)?;
    vm.set_mapped_i32(g_map, 877usize, l2602)?;
    l2603 = 2228703i64;
    l2604 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2605 = s_i32_0;
    ops::i64_store(vm, 0, l2605, 0u32, l2603)?;
    ops::i64_store(vm, 0, l2605, 8u32, l2604)?;
    vm.set_mapped_i32(g_map, 878usize, l2605)?;
    l2606 = 2228704i64;
    l2607 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2608 = s_i32_0;
    ops::i64_store(vm, 0, l2608, 0u32, l2606)?;
    ops::i64_store(vm, 0, l2608, 8u32, l2607)?;
    vm.set_mapped_i32(g_map, 879usize, l2608)?;
    l2609 = 2228705i64;
    l2610 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2611 = s_i32_0;
    ops::i64_store(vm, 0, l2611, 0u32, l2609)?;
    ops::i64_store(vm, 0, l2611, 8u32, l2610)?;
    vm.set_mapped_i32(g_map, 880usize, l2611)?;
    l2612 = 2228706i64;
    l2613 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2614 = s_i32_0;
    ops::i64_store(vm, 0, l2614, 0u32, l2612)?;
    ops::i64_store(vm, 0, l2614, 8u32, l2613)?;
    vm.set_mapped_i32(g_map, 881usize, l2614)?;
    l2615 = 2228707i64;
    l2616 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2617 = s_i32_0;
    ops::i64_store(vm, 0, l2617, 0u32, l2615)?;
    ops::i64_store(vm, 0, l2617, 8u32, l2616)?;
    vm.set_mapped_i32(g_map, 882usize, l2617)?;
    l2618 = 2228708i64;
    l2619 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2620 = s_i32_0;
    ops::i64_store(vm, 0, l2620, 0u32, l2618)?;
    ops::i64_store(vm, 0, l2620, 8u32, l2619)?;
    vm.set_mapped_i32(g_map, 883usize, l2620)?;
    l2621 = 2228709i64;
    l2622 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2623 = s_i32_0;
    ops::i64_store(vm, 0, l2623, 0u32, l2621)?;
    ops::i64_store(vm, 0, l2623, 8u32, l2622)?;
    vm.set_mapped_i32(g_map, 884usize, l2623)?;
    l2624 = 2228710i64;
    l2625 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2626 = s_i32_0;
    ops::i64_store(vm, 0, l2626, 0u32, l2624)?;
    ops::i64_store(vm, 0, l2626, 8u32, l2625)?;
    vm.set_mapped_i32(g_map, 885usize, l2626)?;
    l2627 = 2228711i64;
    l2628 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2629 = s_i32_0;
    ops::i64_store(vm, 0, l2629, 0u32, l2627)?;
    ops::i64_store(vm, 0, l2629, 8u32, l2628)?;
    vm.set_mapped_i32(g_map, 886usize, l2629)?;
    l2630 = 2228712i64;
    l2631 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2632 = s_i32_0;
    ops::i64_store(vm, 0, l2632, 0u32, l2630)?;
    ops::i64_store(vm, 0, l2632, 8u32, l2631)?;
    vm.set_mapped_i32(g_map, 887usize, l2632)?;
    l2633 = 2228713i64;
    l2634 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2635 = s_i32_0;
    ops::i64_store(vm, 0, l2635, 0u32, l2633)?;
    ops::i64_store(vm, 0, l2635, 8u32, l2634)?;
    vm.set_mapped_i32(g_map, 888usize, l2635)?;
    l2636 = 2228714i64;
    l2637 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2638 = s_i32_0;
    ops::i64_store(vm, 0, l2638, 0u32, l2636)?;
    ops::i64_store(vm, 0, l2638, 8u32, l2637)?;
    vm.set_mapped_i32(g_map, 889usize, l2638)?;
    l2639 = 2228715i64;
    l2640 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2641 = s_i32_0;
    ops::i64_store(vm, 0, l2641, 0u32, l2639)?;
    ops::i64_store(vm, 0, l2641, 8u32, l2640)?;
    vm.set_mapped_i32(g_map, 890usize, l2641)?;
    l2642 = 2228716i64;
    l2643 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2644 = s_i32_0;
    ops::i64_store(vm, 0, l2644, 0u32, l2642)?;
    ops::i64_store(vm, 0, l2644, 8u32, l2643)?;
    vm.set_mapped_i32(g_map, 891usize, l2644)?;
    l2645 = 2228717i64;
    l2646 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2647 = s_i32_0;
    ops::i64_store(vm, 0, l2647, 0u32, l2645)?;
    ops::i64_store(vm, 0, l2647, 8u32, l2646)?;
    vm.set_mapped_i32(g_map, 892usize, l2647)?;
    l2648 = 2228718i64;
    l2649 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2650 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2650, 0u32, l2648)?;
    ops::i64_store(vm, 0, l2650, 8u32, l2649)?;
    vm.set_mapped_i32(g_map, 893usize, l2650)?;
    l2651 = 2228719i64;
    l2652 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2653 = s_i32_0;
    ops::i64_store(vm, 0, l2653, 0u32, l2651)?;
    ops::i64_store(vm, 0, l2653, 8u32, l2652)?;
    vm.set_mapped_i32(g_map, 894usize, l2653)?;
    l2654 = 2228720i64;
    l2655 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2656 = s_i32_0;
    ops::i64_store(vm, 0, l2656, 0u32, l2654)?;
    ops::i64_store(vm, 0, l2656, 8u32, l2655)?;
    vm.set_mapped_i32(g_map, 895usize, l2656)?;
    l2657 = 2228721i64;
    l2658 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2659 = s_i32_0;
    ops::i64_store(vm, 0, l2659, 0u32, l2657)?;
    ops::i64_store(vm, 0, l2659, 8u32, l2658)?;
    vm.set_mapped_i32(g_map, 896usize, l2659)?;
    l2660 = 2228722i64;
    l2661 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2662 = s_i32_0;
    ops::i64_store(vm, 0, l2662, 0u32, l2660)?;
    ops::i64_store(vm, 0, l2662, 8u32, l2661)?;
    vm.set_mapped_i32(g_map, 897usize, l2662)?;
    l2663 = 2228723i64;
    l2664 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2665 = s_i32_0;
    ops::i64_store(vm, 0, l2665, 0u32, l2663)?;
    ops::i64_store(vm, 0, l2665, 8u32, l2664)?;
    vm.set_mapped_i32(g_map, 898usize, l2665)?;
    l2666 = 2228724i64;
    l2667 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2668 = s_i32_0;
    ops::i64_store(vm, 0, l2668, 0u32, l2666)?;
    ops::i64_store(vm, 0, l2668, 8u32, l2667)?;
    vm.set_mapped_i32(g_map, 899usize, l2668)?;
    l2669 = 2228725i64;
    l2670 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2671 = s_i32_0;
    ops::i64_store(vm, 0, l2671, 0u32, l2669)?;
    ops::i64_store(vm, 0, l2671, 8u32, l2670)?;
    vm.set_mapped_i32(g_map, 900usize, l2671)?;
    l2672 = 2228726i64;
    l2673 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2674 = s_i32_0;
    ops::i64_store(vm, 0, l2674, 0u32, l2672)?;
    ops::i64_store(vm, 0, l2674, 8u32, l2673)?;
    vm.set_mapped_i32(g_map, 901usize, l2674)?;
    l2675 = 2228727i64;
    l2676 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2677 = s_i32_0;
    ops::i64_store(vm, 0, l2677, 0u32, l2675)?;
    ops::i64_store(vm, 0, l2677, 8u32, l2676)?;
    vm.set_mapped_i32(g_map, 902usize, l2677)?;
    l2678 = 2228728i64;
    l2679 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2680 = s_i32_0;
    ops::i64_store(vm, 0, l2680, 0u32, l2678)?;
    ops::i64_store(vm, 0, l2680, 8u32, l2679)?;
    vm.set_mapped_i32(g_map, 903usize, l2680)?;
    l2681 = 2228729i64;
    l2682 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2683 = s_i32_0;
    ops::i64_store(vm, 0, l2683, 0u32, l2681)?;
    ops::i64_store(vm, 0, l2683, 8u32, l2682)?;
    vm.set_mapped_i32(g_map, 904usize, l2683)?;
    l2684 = 2228730i64;
    l2685 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2686 = s_i32_0;
    ops::i64_store(vm, 0, l2686, 0u32, l2684)?;
    ops::i64_store(vm, 0, l2686, 8u32, l2685)?;
    vm.set_mapped_i32(g_map, 905usize, l2686)?;
    l2687 = 2228731i64;
    l2688 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2689 = s_i32_0;
    ops::i64_store(vm, 0, l2689, 0u32, l2687)?;
    ops::i64_store(vm, 0, l2689, 8u32, l2688)?;
    vm.set_mapped_i32(g_map, 906usize, l2689)?;
    l2690 = 2228732i64;
    l2691 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2692 = s_i32_0;
    ops::i64_store(vm, 0, l2692, 0u32, l2690)?;
    ops::i64_store(vm, 0, l2692, 8u32, l2691)?;
    vm.set_mapped_i32(g_map, 907usize, l2692)?;
    l2693 = 2228733i64;
    l2694 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2695 = s_i32_0;
    ops::i64_store(vm, 0, l2695, 0u32, l2693)?;
    ops::i64_store(vm, 0, l2695, 8u32, l2694)?;
    vm.set_mapped_i32(g_map, 908usize, l2695)?;
    l2696 = 2228734i64;
    l2697 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2698 = s_i32_0;
    ops::i64_store(vm, 0, l2698, 0u32, l2696)?;
    ops::i64_store(vm, 0, l2698, 8u32, l2697)?;
    vm.set_mapped_i32(g_map, 909usize, l2698)?;
    l2699 = 2228735i64;
    l2700 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2701 = s_i32_0;
    ops::i64_store(vm, 0, l2701, 0u32, l2699)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2701, 8u32, l2700)?;
    vm.set_mapped_i32(g_map, 910usize, l2701)?;
    l2702 = 2228736i64;
    l2703 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2704 = s_i32_0;
    ops::i64_store(vm, 0, l2704, 0u32, l2702)?;
    ops::i64_store(vm, 0, l2704, 8u32, l2703)?;
    vm.set_mapped_i32(g_map, 911usize, l2704)?;
    l2705 = 2228737i64;
    l2706 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2707 = s_i32_0;
    ops::i64_store(vm, 0, l2707, 0u32, l2705)?;
    ops::i64_store(vm, 0, l2707, 8u32, l2706)?;
    vm.set_mapped_i32(g_map, 912usize, l2707)?;
    l2708 = 2228738i64;
    l2709 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2710 = s_i32_0;
    ops::i64_store(vm, 0, l2710, 0u32, l2708)?;
    ops::i64_store(vm, 0, l2710, 8u32, l2709)?;
    vm.set_mapped_i32(g_map, 913usize, l2710)?;
    l2711 = 2228739i64;
    l2712 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2713 = s_i32_0;
    ops::i64_store(vm, 0, l2713, 0u32, l2711)?;
    ops::i64_store(vm, 0, l2713, 8u32, l2712)?;
    vm.set_mapped_i32(g_map, 914usize, l2713)?;
    l2714 = 2228740i64;
    l2715 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2716 = s_i32_0;
    ops::i64_store(vm, 0, l2716, 0u32, l2714)?;
    ops::i64_store(vm, 0, l2716, 8u32, l2715)?;
    vm.set_mapped_i32(g_map, 915usize, l2716)?;
    l2717 = 2228741i64;
    l2718 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2719 = s_i32_0;
    ops::i64_store(vm, 0, l2719, 0u32, l2717)?;
    ops::i64_store(vm, 0, l2719, 8u32, l2718)?;
    vm.set_mapped_i32(g_map, 916usize, l2719)?;
    l2720 = 2228742i64;
    l2721 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2722 = s_i32_0;
    ops::i64_store(vm, 0, l2722, 0u32, l2720)?;
    ops::i64_store(vm, 0, l2722, 8u32, l2721)?;
    vm.set_mapped_i32(g_map, 917usize, l2722)?;
    l2723 = 2228743i64;
    l2724 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2725 = s_i32_0;
    ops::i64_store(vm, 0, l2725, 0u32, l2723)?;
    ops::i64_store(vm, 0, l2725, 8u32, l2724)?;
    vm.set_mapped_i32(g_map, 918usize, l2725)?;
    l2726 = 2228744i64;
    l2727 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2728 = s_i32_0;
    ops::i64_store(vm, 0, l2728, 0u32, l2726)?;
    ops::i64_store(vm, 0, l2728, 8u32, l2727)?;
    vm.set_mapped_i32(g_map, 919usize, l2728)?;
    l2729 = 2228745i64;
    l2730 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2731 = s_i32_0;
    ops::i64_store(vm, 0, l2731, 0u32, l2729)?;
    ops::i64_store(vm, 0, l2731, 8u32, l2730)?;
    vm.set_mapped_i32(g_map, 920usize, l2731)?;
    l2732 = 2228746i64;
    l2733 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2734 = s_i32_0;
    ops::i64_store(vm, 0, l2734, 0u32, l2732)?;
    ops::i64_store(vm, 0, l2734, 8u32, l2733)?;
    vm.set_mapped_i32(g_map, 921usize, l2734)?;
    l2735 = 2228747i64;
    l2736 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2737 = s_i32_0;
    ops::i64_store(vm, 0, l2737, 0u32, l2735)?;
    ops::i64_store(vm, 0, l2737, 8u32, l2736)?;
    vm.set_mapped_i32(g_map, 922usize, l2737)?;
    l2738 = 2228748i64;
    l2739 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2740 = s_i32_0;
    ops::i64_store(vm, 0, l2740, 0u32, l2738)?;
    ops::i64_store(vm, 0, l2740, 8u32, l2739)?;
    vm.set_mapped_i32(g_map, 923usize, l2740)?;
    l2741 = 2228749i64;
    l2742 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2743 = s_i32_0;
    ops::i64_store(vm, 0, l2743, 0u32, l2741)?;
    ops::i64_store(vm, 0, l2743, 8u32, l2742)?;
    vm.set_mapped_i32(g_map, 924usize, l2743)?;
    l2744 = 2228750i64;
    l2745 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2746 = s_i32_0;
    ops::i64_store(vm, 0, l2746, 0u32, l2744)?;
    ops::i64_store(vm, 0, l2746, 8u32, l2745)?;
    vm.set_mapped_i32(g_map, 925usize, l2746)?;
    l2747 = 2228751i64;
    l2748 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2749 = s_i32_0;
    ops::i64_store(vm, 0, l2749, 0u32, l2747)?;
    ops::i64_store(vm, 0, l2749, 8u32, l2748)?;
    vm.set_mapped_i32(g_map, 926usize, l2749)?;
    l2750 = 2228752i64;
    l2751 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2752 = s_i32_0;
    ops::i64_store(vm, 0, l2752, 0u32, l2750)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2752, 8u32, l2751)?;
    vm.set_mapped_i32(g_map, 927usize, l2752)?;
    l2753 = 2228753i64;
    l2754 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2755 = s_i32_0;
    ops::i64_store(vm, 0, l2755, 0u32, l2753)?;
    ops::i64_store(vm, 0, l2755, 8u32, l2754)?;
    vm.set_mapped_i32(g_map, 928usize, l2755)?;
    l2756 = 2228754i64;
    l2757 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2758 = s_i32_0;
    ops::i64_store(vm, 0, l2758, 0u32, l2756)?;
    ops::i64_store(vm, 0, l2758, 8u32, l2757)?;
    vm.set_mapped_i32(g_map, 929usize, l2758)?;
    l2759 = 2228755i64;
    l2760 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2761 = s_i32_0;
    ops::i64_store(vm, 0, l2761, 0u32, l2759)?;
    ops::i64_store(vm, 0, l2761, 8u32, l2760)?;
    vm.set_mapped_i32(g_map, 930usize, l2761)?;
    l2762 = 2228756i64;
    l2763 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2764 = s_i32_0;
    ops::i64_store(vm, 0, l2764, 0u32, l2762)?;
    ops::i64_store(vm, 0, l2764, 8u32, l2763)?;
    vm.set_mapped_i32(g_map, 931usize, l2764)?;
    l2765 = 2228757i64;
    l2766 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2767 = s_i32_0;
    ops::i64_store(vm, 0, l2767, 0u32, l2765)?;
    ops::i64_store(vm, 0, l2767, 8u32, l2766)?;
    vm.set_mapped_i32(g_map, 932usize, l2767)?;
    l2768 = 2228758i64;
    l2769 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2770 = s_i32_0;
    ops::i64_store(vm, 0, l2770, 0u32, l2768)?;
    ops::i64_store(vm, 0, l2770, 8u32, l2769)?;
    vm.set_mapped_i32(g_map, 933usize, l2770)?;
    l2771 = 2228759i64;
    l2772 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2773 = s_i32_0;
    ops::i64_store(vm, 0, l2773, 0u32, l2771)?;
    ops::i64_store(vm, 0, l2773, 8u32, l2772)?;
    vm.set_mapped_i32(g_map, 934usize, l2773)?;
    l2774 = 2228760i64;
    l2775 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2776 = s_i32_0;
    ops::i64_store(vm, 0, l2776, 0u32, l2774)?;
    ops::i64_store(vm, 0, l2776, 8u32, l2775)?;
    vm.set_mapped_i32(g_map, 935usize, l2776)?;
    l2777 = 2228761i64;
    l2778 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2779 = s_i32_0;
    ops::i64_store(vm, 0, l2779, 0u32, l2777)?;
    ops::i64_store(vm, 0, l2779, 8u32, l2778)?;
    vm.set_mapped_i32(g_map, 936usize, l2779)?;
    l2780 = 2228762i64;
    l2781 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2782 = s_i32_0;
    ops::i64_store(vm, 0, l2782, 0u32, l2780)?;
    ops::i64_store(vm, 0, l2782, 8u32, l2781)?;
    vm.set_mapped_i32(g_map, 937usize, l2782)?;
    l2783 = 2228763i64;
    l2784 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2785 = s_i32_0;
    ops::i64_store(vm, 0, l2785, 0u32, l2783)?;
    ops::i64_store(vm, 0, l2785, 8u32, l2784)?;
    vm.set_mapped_i32(g_map, 938usize, l2785)?;
    l2786 = 2228764i64;
    l2787 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2788 = s_i32_0;
    ops::i64_store(vm, 0, l2788, 0u32, l2786)?;
    ops::i64_store(vm, 0, l2788, 8u32, l2787)?;
    vm.set_mapped_i32(g_map, 939usize, l2788)?;
    l2789 = 2228765i64;
    l2790 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2791 = s_i32_0;
    ops::i64_store(vm, 0, l2791, 0u32, l2789)?;
    ops::i64_store(vm, 0, l2791, 8u32, l2790)?;
    vm.set_mapped_i32(g_map, 940usize, l2791)?;
    l2792 = 2228766i64;
    l2793 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2794 = s_i32_0;
    ops::i64_store(vm, 0, l2794, 0u32, l2792)?;
    ops::i64_store(vm, 0, l2794, 8u32, l2793)?;
    vm.set_mapped_i32(g_map, 941usize, l2794)?;
    l2795 = 2228767i64;
    l2796 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2797 = s_i32_0;
    ops::i64_store(vm, 0, l2797, 0u32, l2795)?;
    ops::i64_store(vm, 0, l2797, 8u32, l2796)?;
    vm.set_mapped_i32(g_map, 942usize, l2797)?;
    l2798 = 2228768i64;
    l2799 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2800 = s_i32_0;
    ops::i64_store(vm, 0, l2800, 0u32, l2798)?;
    ops::i64_store(vm, 0, l2800, 8u32, l2799)?;
    vm.set_mapped_i32(g_map, 943usize, l2800)?;
    l2801 = 2228769i64;
    l2802 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2803 = s_i32_0;
    ops::i64_store(vm, 0, l2803, 0u32, l2801)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l2803, 8u32, l2802)?;
    vm.set_mapped_i32(g_map, 944usize, l2803)?;
    l2804 = 2228770i64;
    l2805 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2806 = s_i32_0;
    ops::i64_store(vm, 0, l2806, 0u32, l2804)?;
    ops::i64_store(vm, 0, l2806, 8u32, l2805)?;
    vm.set_mapped_i32(g_map, 945usize, l2806)?;
    l2807 = 2228771i64;
    l2808 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2809 = s_i32_0;
    ops::i64_store(vm, 0, l2809, 0u32, l2807)?;
    ops::i64_store(vm, 0, l2809, 8u32, l2808)?;
    vm.set_mapped_i32(g_map, 946usize, l2809)?;
    l2810 = 2228772i64;
    l2811 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2812 = s_i32_0;
    ops::i64_store(vm, 0, l2812, 0u32, l2810)?;
    ops::i64_store(vm, 0, l2812, 8u32, l2811)?;
    vm.set_mapped_i32(g_map, 947usize, l2812)?;
    l2813 = 2228773i64;
    l2814 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2815 = s_i32_0;
    ops::i64_store(vm, 0, l2815, 0u32, l2813)?;
    ops::i64_store(vm, 0, l2815, 8u32, l2814)?;
    vm.set_mapped_i32(g_map, 948usize, l2815)?;
    l2816 = 2228774i64;
    l2817 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2818 = s_i32_0;
    ops::i64_store(vm, 0, l2818, 0u32, l2816)?;
    ops::i64_store(vm, 0, l2818, 8u32, l2817)?;
    vm.set_mapped_i32(g_map, 949usize, l2818)?;
    l2819 = 2228775i64;
    l2820 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2821 = s_i32_0;
    ops::i64_store(vm, 0, l2821, 0u32, l2819)?;
    ops::i64_store(vm, 0, l2821, 8u32, l2820)?;
    vm.set_mapped_i32(g_map, 950usize, l2821)?;
    l2822 = 2228776i64;
    l2823 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2824 = s_i32_0;
    ops::i64_store(vm, 0, l2824, 0u32, l2822)?;
    ops::i64_store(vm, 0, l2824, 8u32, l2823)?;
    vm.set_mapped_i32(g_map, 951usize, l2824)?;
    l2825 = 2228777i64;
    l2826 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2827 = s_i32_0;
    ops::i64_store(vm, 0, l2827, 0u32, l2825)?;
    ops::i64_store(vm, 0, l2827, 8u32, l2826)?;
    vm.set_mapped_i32(g_map, 952usize, l2827)?;
    l2828 = 2228778i64;
    l2829 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2830 = s_i32_0;
    ops::i64_store(vm, 0, l2830, 0u32, l2828)?;
    ops::i64_store(vm, 0, l2830, 8u32, l2829)?;
    vm.set_mapped_i32(g_map, 953usize, l2830)?;
    l2831 = 2228779i64;
    l2832 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2833 = s_i32_0;
    ops::i64_store(vm, 0, l2833, 0u32, l2831)?;
    ops::i64_store(vm, 0, l2833, 8u32, l2832)?;
    vm.set_mapped_i32(g_map, 954usize, l2833)?;
    l2834 = 2228780i64;
    l2835 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2836 = s_i32_0;
    ops::i64_store(vm, 0, l2836, 0u32, l2834)?;
    ops::i64_store(vm, 0, l2836, 8u32, l2835)?;
    vm.set_mapped_i32(g_map, 955usize, l2836)?;
    l2837 = 2228781i64;
    l2838 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2839 = s_i32_0;
    ops::i64_store(vm, 0, l2839, 0u32, l2837)?;
    ops::i64_store(vm, 0, l2839, 8u32, l2838)?;
    vm.set_mapped_i32(g_map, 956usize, l2839)?;
    l2840 = 2228782i64;
    l2841 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2842 = s_i32_0;
    ops::i64_store(vm, 0, l2842, 0u32, l2840)?;
    ops::i64_store(vm, 0, l2842, 8u32, l2841)?;
    vm.set_mapped_i32(g_map, 957usize, l2842)?;
    l2843 = 2228783i64;
    l2844 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2845 = s_i32_0;
    ops::i64_store(vm, 0, l2845, 0u32, l2843)?;
    ops::i64_store(vm, 0, l2845, 8u32, l2844)?;
    vm.set_mapped_i32(g_map, 958usize, l2845)?;
    l2846 = 2228784i64;
    l2847 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2848 = s_i32_0;
    ops::i64_store(vm, 0, l2848, 0u32, l2846)?;
    ops::i64_store(vm, 0, l2848, 8u32, l2847)?;
    vm.set_mapped_i32(g_map, 959usize, l2848)?;
    l2849 = 2228785i64;
    l2850 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2851 = s_i32_0;
    ops::i64_store(vm, 0, l2851, 0u32, l2849)?;
    ops::i64_store(vm, 0, l2851, 8u32, l2850)?;
    vm.set_mapped_i32(g_map, 960usize, l2851)?;
    l2852 = 2228786i64;
    l2853 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2854 = s_i32_0;
    ops::i64_store(vm, 0, l2854, 0u32, l2852)?;
    ops::i64_store(vm, 0, l2854, 8u32, l2853)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 961usize, l2854)?;
    l2855 = 2228787i64;
    l2856 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2857 = s_i32_0;
    ops::i64_store(vm, 0, l2857, 0u32, l2855)?;
    ops::i64_store(vm, 0, l2857, 8u32, l2856)?;
    vm.set_mapped_i32(g_map, 962usize, l2857)?;
    l2858 = 2228788i64;
    l2859 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2860 = s_i32_0;
    ops::i64_store(vm, 0, l2860, 0u32, l2858)?;
    ops::i64_store(vm, 0, l2860, 8u32, l2859)?;
    vm.set_mapped_i32(g_map, 963usize, l2860)?;
    l2861 = 2228789i64;
    l2862 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2863 = s_i32_0;
    ops::i64_store(vm, 0, l2863, 0u32, l2861)?;
    ops::i64_store(vm, 0, l2863, 8u32, l2862)?;
    vm.set_mapped_i32(g_map, 964usize, l2863)?;
    l2864 = 2228790i64;
    l2865 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2866 = s_i32_0;
    ops::i64_store(vm, 0, l2866, 0u32, l2864)?;
    ops::i64_store(vm, 0, l2866, 8u32, l2865)?;
    vm.set_mapped_i32(g_map, 965usize, l2866)?;
    l2867 = 2228791i64;
    l2868 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2869 = s_i32_0;
    ops::i64_store(vm, 0, l2869, 0u32, l2867)?;
    ops::i64_store(vm, 0, l2869, 8u32, l2868)?;
    vm.set_mapped_i32(g_map, 966usize, l2869)?;
    l2870 = 2228792i64;
    l2871 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2872 = s_i32_0;
    ops::i64_store(vm, 0, l2872, 0u32, l2870)?;
    ops::i64_store(vm, 0, l2872, 8u32, l2871)?;
    vm.set_mapped_i32(g_map, 967usize, l2872)?;
    l2873 = 2228793i64;
    l2874 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2875 = s_i32_0;
    ops::i64_store(vm, 0, l2875, 0u32, l2873)?;
    ops::i64_store(vm, 0, l2875, 8u32, l2874)?;
    vm.set_mapped_i32(g_map, 968usize, l2875)?;
    l2876 = 2228794i64;
    l2877 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2878 = s_i32_0;
    ops::i64_store(vm, 0, l2878, 0u32, l2876)?;
    ops::i64_store(vm, 0, l2878, 8u32, l2877)?;
    vm.set_mapped_i32(g_map, 969usize, l2878)?;
    l2879 = 2228795i64;
    l2880 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2881 = s_i32_0;
    ops::i64_store(vm, 0, l2881, 0u32, l2879)?;
    ops::i64_store(vm, 0, l2881, 8u32, l2880)?;
    vm.set_mapped_i32(g_map, 970usize, l2881)?;
    l2882 = 2228796i64;
    l2883 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2884 = s_i32_0;
    ops::i64_store(vm, 0, l2884, 0u32, l2882)?;
    ops::i64_store(vm, 0, l2884, 8u32, l2883)?;
    vm.set_mapped_i32(g_map, 971usize, l2884)?;
    l2885 = 2228797i64;
    l2886 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2887 = s_i32_0;
    ops::i64_store(vm, 0, l2887, 0u32, l2885)?;
    ops::i64_store(vm, 0, l2887, 8u32, l2886)?;
    vm.set_mapped_i32(g_map, 972usize, l2887)?;
    l2888 = 2228798i64;
    l2889 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2890 = s_i32_0;
    ops::i64_store(vm, 0, l2890, 0u32, l2888)?;
    ops::i64_store(vm, 0, l2890, 8u32, l2889)?;
    vm.set_mapped_i32(g_map, 973usize, l2890)?;
    l2891 = 2228799i64;
    l2892 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2893 = s_i32_0;
    ops::i64_store(vm, 0, l2893, 0u32, l2891)?;
    ops::i64_store(vm, 0, l2893, 8u32, l2892)?;
    vm.set_mapped_i32(g_map, 974usize, l2893)?;
    l2894 = 2228800i64;
    l2895 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2896 = s_i32_0;
    ops::i64_store(vm, 0, l2896, 0u32, l2894)?;
    ops::i64_store(vm, 0, l2896, 8u32, l2895)?;
    vm.set_mapped_i32(g_map, 975usize, l2896)?;
    l2897 = 2228801i64;
    l2898 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2899 = s_i32_0;
    ops::i64_store(vm, 0, l2899, 0u32, l2897)?;
    ops::i64_store(vm, 0, l2899, 8u32, l2898)?;
    vm.set_mapped_i32(g_map, 976usize, l2899)?;
    l2900 = 2228802i64;
    l2901 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2902 = s_i32_0;
    ops::i64_store(vm, 0, l2902, 0u32, l2900)?;
    ops::i64_store(vm, 0, l2902, 8u32, l2901)?;
    vm.set_mapped_i32(g_map, 977usize, l2902)?;
    l2903 = 2228803i64;
    l2904 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2905 = s_i32_0;
    ops::i64_store(vm, 0, l2905, 0u32, l2903)?;
    ops::i64_store(vm, 0, l2905, 8u32, l2904)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 978usize, l2905)?;
    l2906 = 2228804i64;
    l2907 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2908 = s_i32_0;
    ops::i64_store(vm, 0, l2908, 0u32, l2906)?;
    ops::i64_store(vm, 0, l2908, 8u32, l2907)?;
    vm.set_mapped_i32(g_map, 979usize, l2908)?;
    l2909 = 2228805i64;
    l2910 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2911 = s_i32_0;
    ops::i64_store(vm, 0, l2911, 0u32, l2909)?;
    ops::i64_store(vm, 0, l2911, 8u32, l2910)?;
    vm.set_mapped_i32(g_map, 980usize, l2911)?;
    l2912 = 2228806i64;
    l2913 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2914 = s_i32_0;
    ops::i64_store(vm, 0, l2914, 0u32, l2912)?;
    ops::i64_store(vm, 0, l2914, 8u32, l2913)?;
    vm.set_mapped_i32(g_map, 981usize, l2914)?;
    l2915 = 2228807i64;
    l2916 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2917 = s_i32_0;
    ops::i64_store(vm, 0, l2917, 0u32, l2915)?;
    ops::i64_store(vm, 0, l2917, 8u32, l2916)?;
    vm.set_mapped_i32(g_map, 982usize, l2917)?;
    l2918 = 2228808i64;
    l2919 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2920 = s_i32_0;
    ops::i64_store(vm, 0, l2920, 0u32, l2918)?;
    ops::i64_store(vm, 0, l2920, 8u32, l2919)?;
    vm.set_mapped_i32(g_map, 983usize, l2920)?;
    l2921 = 2228809i64;
    l2922 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2923 = s_i32_0;
    ops::i64_store(vm, 0, l2923, 0u32, l2921)?;
    ops::i64_store(vm, 0, l2923, 8u32, l2922)?;
    vm.set_mapped_i32(g_map, 984usize, l2923)?;
    l2924 = 2228810i64;
    l2925 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2926 = s_i32_0;
    ops::i64_store(vm, 0, l2926, 0u32, l2924)?;
    ops::i64_store(vm, 0, l2926, 8u32, l2925)?;
    vm.set_mapped_i32(g_map, 985usize, l2926)?;
    l2927 = 2228811i64;
    l2928 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2929 = s_i32_0;
    ops::i64_store(vm, 0, l2929, 0u32, l2927)?;
    ops::i64_store(vm, 0, l2929, 8u32, l2928)?;
    vm.set_mapped_i32(g_map, 986usize, l2929)?;
    l2930 = 2228812i64;
    l2931 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2932 = s_i32_0;
    ops::i64_store(vm, 0, l2932, 0u32, l2930)?;
    ops::i64_store(vm, 0, l2932, 8u32, l2931)?;
    vm.set_mapped_i32(g_map, 987usize, l2932)?;
    l2933 = 2228813i64;
    l2934 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2935 = s_i32_0;
    ops::i64_store(vm, 0, l2935, 0u32, l2933)?;
    ops::i64_store(vm, 0, l2935, 8u32, l2934)?;
    vm.set_mapped_i32(g_map, 988usize, l2935)?;
    l2936 = 2228814i64;
    l2937 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2938 = s_i32_0;
    ops::i64_store(vm, 0, l2938, 0u32, l2936)?;
    ops::i64_store(vm, 0, l2938, 8u32, l2937)?;
    vm.set_mapped_i32(g_map, 989usize, l2938)?;
    l2939 = 2228815i64;
    l2940 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2941 = s_i32_0;
    ops::i64_store(vm, 0, l2941, 0u32, l2939)?;
    ops::i64_store(vm, 0, l2941, 8u32, l2940)?;
    vm.set_mapped_i32(g_map, 990usize, l2941)?;
    l2942 = 2228816i64;
    l2943 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2944 = s_i32_0;
    ops::i64_store(vm, 0, l2944, 0u32, l2942)?;
    ops::i64_store(vm, 0, l2944, 8u32, l2943)?;
    vm.set_mapped_i32(g_map, 991usize, l2944)?;
    l2945 = 2228817i64;
    l2946 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2947 = s_i32_0;
    ops::i64_store(vm, 0, l2947, 0u32, l2945)?;
    ops::i64_store(vm, 0, l2947, 8u32, l2946)?;
    vm.set_mapped_i32(g_map, 992usize, l2947)?;
    l2948 = 2228818i64;
    l2949 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2950 = s_i32_0;
    ops::i64_store(vm, 0, l2950, 0u32, l2948)?;
    ops::i64_store(vm, 0, l2950, 8u32, l2949)?;
    vm.set_mapped_i32(g_map, 993usize, l2950)?;
    l2951 = 2228819i64;
    l2952 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2953 = s_i32_0;
    ops::i64_store(vm, 0, l2953, 0u32, l2951)?;
    ops::i64_store(vm, 0, l2953, 8u32, l2952)?;
    vm.set_mapped_i32(g_map, 994usize, l2953)?;
    l2954 = 2228820i64;
    l2955 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2956 = s_i32_0;
    ops::i64_store(vm, 0, l2956, 0u32, l2954)?;
    ops::i64_store(vm, 0, l2956, 8u32, l2955)?;
    vm.set_mapped_i32(g_map, 995usize, l2956)?;
    vm.deduct_1(host)?;
    l2957 = 2228821i64;
    l2958 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2959 = s_i32_0;
    ops::i64_store(vm, 0, l2959, 0u32, l2957)?;
    ops::i64_store(vm, 0, l2959, 8u32, l2958)?;
    vm.set_mapped_i32(g_map, 996usize, l2959)?;
    l2960 = 2228822i64;
    l2961 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2962 = s_i32_0;
    ops::i64_store(vm, 0, l2962, 0u32, l2960)?;
    ops::i64_store(vm, 0, l2962, 8u32, l2961)?;
    vm.set_mapped_i32(g_map, 997usize, l2962)?;
    l2963 = 2228823i64;
    l2964 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2965 = s_i32_0;
    ops::i64_store(vm, 0, l2965, 0u32, l2963)?;
    ops::i64_store(vm, 0, l2965, 8u32, l2964)?;
    vm.set_mapped_i32(g_map, 998usize, l2965)?;
    l2966 = 2228824i64;
    l2967 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2968 = s_i32_0;
    ops::i64_store(vm, 0, l2968, 0u32, l2966)?;
    ops::i64_store(vm, 0, l2968, 8u32, l2967)?;
    vm.set_mapped_i32(g_map, 999usize, l2968)?;
    l2969 = 2228825i64;
    l2970 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2971 = s_i32_0;
    ops::i64_store(vm, 0, l2971, 0u32, l2969)?;
    ops::i64_store(vm, 0, l2971, 8u32, l2970)?;
    vm.set_mapped_i32(g_map, 1000usize, l2971)?;
    l2972 = 2228826i64;
    l2973 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2974 = s_i32_0;
    ops::i64_store(vm, 0, l2974, 0u32, l2972)?;
    ops::i64_store(vm, 0, l2974, 8u32, l2973)?;
    vm.set_mapped_i32(g_map, 1001usize, l2974)?;
    l2975 = 2228827i64;
    l2976 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2977 = s_i32_0;
    ops::i64_store(vm, 0, l2977, 0u32, l2975)?;
    ops::i64_store(vm, 0, l2977, 8u32, l2976)?;
    vm.set_mapped_i32(g_map, 1002usize, l2977)?;
    l2978 = 2228828i64;
    l2979 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2980 = s_i32_0;
    ops::i64_store(vm, 0, l2980, 0u32, l2978)?;
    ops::i64_store(vm, 0, l2980, 8u32, l2979)?;
    vm.set_mapped_i32(g_map, 1003usize, l2980)?;
    l2981 = 2228829i64;
    l2982 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2983 = s_i32_0;
    ops::i64_store(vm, 0, l2983, 0u32, l2981)?;
    ops::i64_store(vm, 0, l2983, 8u32, l2982)?;
    vm.set_mapped_i32(g_map, 1004usize, l2983)?;
    l2984 = 2228830i64;
    l2985 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2986 = s_i32_0;
    ops::i64_store(vm, 0, l2986, 0u32, l2984)?;
    ops::i64_store(vm, 0, l2986, 8u32, l2985)?;
    vm.set_mapped_i32(g_map, 1005usize, l2986)?;
    l2987 = 2228831i64;
    l2988 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2989 = s_i32_0;
    ops::i64_store(vm, 0, l2989, 0u32, l2987)?;
    ops::i64_store(vm, 0, l2989, 8u32, l2988)?;
    vm.set_mapped_i32(g_map, 1006usize, l2989)?;
    l2990 = 2228832i64;
    l2991 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2992 = s_i32_0;
    ops::i64_store(vm, 0, l2992, 0u32, l2990)?;
    ops::i64_store(vm, 0, l2992, 8u32, l2991)?;
    vm.set_mapped_i32(g_map, 1007usize, l2992)?;
    l2993 = 2228833i64;
    l2994 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2995 = s_i32_0;
    ops::i64_store(vm, 0, l2995, 0u32, l2993)?;
    ops::i64_store(vm, 0, l2995, 8u32, l2994)?;
    vm.set_mapped_i32(g_map, 1008usize, l2995)?;
    l2996 = 2228834i64;
    l2997 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2998 = s_i32_0;
    ops::i64_store(vm, 0, l2998, 0u32, l2996)?;
    ops::i64_store(vm, 0, l2998, 8u32, l2997)?;
    vm.set_mapped_i32(g_map, 1009usize, l2998)?;
    l2999 = 2228835i64;
    l3000 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3001 = s_i32_0;
    ops::i64_store(vm, 0, l3001, 0u32, l2999)?;
    ops::i64_store(vm, 0, l3001, 8u32, l3000)?;
    vm.set_mapped_i32(g_map, 1010usize, l3001)?;
    l3002 = 2228836i64;
    l3003 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3004 = s_i32_0;
    ops::i64_store(vm, 0, l3004, 0u32, l3002)?;
    ops::i64_store(vm, 0, l3004, 8u32, l3003)?;
    vm.set_mapped_i32(g_map, 1011usize, l3004)?;
    l3005 = 2228837i64;
    l3006 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3007 = s_i32_0;
    ops::i64_store(vm, 0, l3007, 0u32, l3005)?;
    ops::i64_store(vm, 0, l3007, 8u32, l3006)?;
    vm.set_mapped_i32(g_map, 1012usize, l3007)?;
    vm.deduct_1(host)?;
    l3008 = 2228838i64;
    l3009 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3010 = s_i32_0;
    ops::i64_store(vm, 0, l3010, 0u32, l3008)?;
    ops::i64_store(vm, 0, l3010, 8u32, l3009)?;
    vm.set_mapped_i32(g_map, 1013usize, l3010)?;
    l3011 = 2228839i64;
    l3012 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3013 = s_i32_0;
    ops::i64_store(vm, 0, l3013, 0u32, l3011)?;
    ops::i64_store(vm, 0, l3013, 8u32, l3012)?;
    vm.set_mapped_i32(g_map, 1014usize, l3013)?;
    l3014 = 2228840i64;
    l3015 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3016 = s_i32_0;
    ops::i64_store(vm, 0, l3016, 0u32, l3014)?;
    ops::i64_store(vm, 0, l3016, 8u32, l3015)?;
    vm.set_mapped_i32(g_map, 1015usize, l3016)?;
    l3017 = 2228841i64;
    l3018 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3019 = s_i32_0;
    ops::i64_store(vm, 0, l3019, 0u32, l3017)?;
    ops::i64_store(vm, 0, l3019, 8u32, l3018)?;
    vm.set_mapped_i32(g_map, 1016usize, l3019)?;
    l3020 = 2228842i64;
    l3021 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3022 = s_i32_0;
    ops::i64_store(vm, 0, l3022, 0u32, l3020)?;
    ops::i64_store(vm, 0, l3022, 8u32, l3021)?;
    vm.set_mapped_i32(g_map, 1017usize, l3022)?;
    l3023 = 2228843i64;
    l3024 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3025 = s_i32_0;
    ops::i64_store(vm, 0, l3025, 0u32, l3023)?;
    ops::i64_store(vm, 0, l3025, 8u32, l3024)?;
    vm.set_mapped_i32(g_map, 1018usize, l3025)?;
    l3026 = 2228844i64;
    l3027 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3028 = s_i32_0;
    ops::i64_store(vm, 0, l3028, 0u32, l3026)?;
    ops::i64_store(vm, 0, l3028, 8u32, l3027)?;
    vm.set_mapped_i32(g_map, 1019usize, l3028)?;
    l3029 = 2228845i64;
    l3030 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3031 = s_i32_0;
    ops::i64_store(vm, 0, l3031, 0u32, l3029)?;
    ops::i64_store(vm, 0, l3031, 8u32, l3030)?;
    vm.set_mapped_i32(g_map, 1020usize, l3031)?;
    l3032 = 2228846i64;
    l3033 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3034 = s_i32_0;
    ops::i64_store(vm, 0, l3034, 0u32, l3032)?;
    ops::i64_store(vm, 0, l3034, 8u32, l3033)?;
    vm.set_mapped_i32(g_map, 1021usize, l3034)?;
    l3035 = 2228847i64;
    l3036 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3037 = s_i32_0;
    ops::i64_store(vm, 0, l3037, 0u32, l3035)?;
    ops::i64_store(vm, 0, l3037, 8u32, l3036)?;
    vm.set_mapped_i32(g_map, 1022usize, l3037)?;
    l3038 = 2228848i64;
    l3039 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3040 = s_i32_0;
    ops::i64_store(vm, 0, l3040, 0u32, l3038)?;
    ops::i64_store(vm, 0, l3040, 8u32, l3039)?;
    vm.set_mapped_i32(g_map, 1023usize, l3040)?;
    l3041 = 2228849i64;
    l3042 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3043 = s_i32_0;
    ops::i64_store(vm, 0, l3043, 0u32, l3041)?;
    ops::i64_store(vm, 0, l3043, 8u32, l3042)?;
    vm.set_mapped_i32(g_map, 1024usize, l3043)?;
    l3044 = 2228850i64;
    l3045 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3046 = s_i32_0;
    ops::i64_store(vm, 0, l3046, 0u32, l3044)?;
    ops::i64_store(vm, 0, l3046, 8u32, l3045)?;
    vm.set_mapped_i32(g_map, 1025usize, l3046)?;
    l3047 = 2228851i64;
    l3048 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3049 = s_i32_0;
    ops::i64_store(vm, 0, l3049, 0u32, l3047)?;
    ops::i64_store(vm, 0, l3049, 8u32, l3048)?;
    vm.set_mapped_i32(g_map, 1026usize, l3049)?;
    l3050 = 2228852i64;
    l3051 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3052 = s_i32_0;
    ops::i64_store(vm, 0, l3052, 0u32, l3050)?;
    ops::i64_store(vm, 0, l3052, 8u32, l3051)?;
    vm.set_mapped_i32(g_map, 1027usize, l3052)?;
    l3053 = 2228853i64;
    l3054 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3055 = s_i32_0;
    ops::i64_store(vm, 0, l3055, 0u32, l3053)?;
    ops::i64_store(vm, 0, l3055, 8u32, l3054)?;
    vm.set_mapped_i32(g_map, 1028usize, l3055)?;
    l3056 = 2228854i64;
    l3057 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3058 = s_i32_0;
    ops::i64_store(vm, 0, l3058, 0u32, l3056)?;
    ops::i64_store(vm, 0, l3058, 8u32, l3057)?;
    vm.set_mapped_i32(g_map, 1029usize, l3058)?;
    l3059 = 2228855i64;
    vm.deduct_1(host)?;
    l3060 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3061 = s_i32_0;
    ops::i64_store(vm, 0, l3061, 0u32, l3059)?;
    ops::i64_store(vm, 0, l3061, 8u32, l3060)?;
    vm.set_mapped_i32(g_map, 1030usize, l3061)?;
    l3062 = 2228856i64;
    l3063 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3064 = s_i32_0;
    ops::i64_store(vm, 0, l3064, 0u32, l3062)?;
    ops::i64_store(vm, 0, l3064, 8u32, l3063)?;
    vm.set_mapped_i32(g_map, 1031usize, l3064)?;
    l3065 = 2228857i64;
    l3066 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3067 = s_i32_0;
    ops::i64_store(vm, 0, l3067, 0u32, l3065)?;
    ops::i64_store(vm, 0, l3067, 8u32, l3066)?;
    vm.set_mapped_i32(g_map, 1032usize, l3067)?;
    l3068 = 2228858i64;
    l3069 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3070 = s_i32_0;
    ops::i64_store(vm, 0, l3070, 0u32, l3068)?;
    ops::i64_store(vm, 0, l3070, 8u32, l3069)?;
    vm.set_mapped_i32(g_map, 1033usize, l3070)?;
    l3071 = 2228859i64;
    l3072 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3073 = s_i32_0;
    ops::i64_store(vm, 0, l3073, 0u32, l3071)?;
    ops::i64_store(vm, 0, l3073, 8u32, l3072)?;
    vm.set_mapped_i32(g_map, 1034usize, l3073)?;
    l3074 = 2228860i64;
    l3075 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3076 = s_i32_0;
    ops::i64_store(vm, 0, l3076, 0u32, l3074)?;
    ops::i64_store(vm, 0, l3076, 8u32, l3075)?;
    vm.set_mapped_i32(g_map, 1035usize, l3076)?;
    l3077 = 2228861i64;
    l3078 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3079 = s_i32_0;
    ops::i64_store(vm, 0, l3079, 0u32, l3077)?;
    ops::i64_store(vm, 0, l3079, 8u32, l3078)?;
    vm.set_mapped_i32(g_map, 1036usize, l3079)?;
    l3080 = 2228862i64;
    l3081 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3082 = s_i32_0;
    ops::i64_store(vm, 0, l3082, 0u32, l3080)?;
    ops::i64_store(vm, 0, l3082, 8u32, l3081)?;
    vm.set_mapped_i32(g_map, 1037usize, l3082)?;
    l3083 = 2228863i64;
    l3084 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3085 = s_i32_0;
    ops::i64_store(vm, 0, l3085, 0u32, l3083)?;
    ops::i64_store(vm, 0, l3085, 8u32, l3084)?;
    vm.set_mapped_i32(g_map, 1038usize, l3085)?;
    l3086 = 2228864i64;
    l3087 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3088 = s_i32_0;
    ops::i64_store(vm, 0, l3088, 0u32, l3086)?;
    ops::i64_store(vm, 0, l3088, 8u32, l3087)?;
    vm.set_mapped_i32(g_map, 1039usize, l3088)?;
    l3089 = 2228865i64;
    l3090 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3091 = s_i32_0;
    ops::i64_store(vm, 0, l3091, 0u32, l3089)?;
    ops::i64_store(vm, 0, l3091, 8u32, l3090)?;
    vm.set_mapped_i32(g_map, 1040usize, l3091)?;
    l3092 = 2228866i64;
    l3093 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3094 = s_i32_0;
    ops::i64_store(vm, 0, l3094, 0u32, l3092)?;
    ops::i64_store(vm, 0, l3094, 8u32, l3093)?;
    vm.set_mapped_i32(g_map, 1041usize, l3094)?;
    l3095 = 2228867i64;
    l3096 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3097 = s_i32_0;
    ops::i64_store(vm, 0, l3097, 0u32, l3095)?;
    ops::i64_store(vm, 0, l3097, 8u32, l3096)?;
    vm.set_mapped_i32(g_map, 1042usize, l3097)?;
    l3098 = 2228868i64;
    l3099 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3100 = s_i32_0;
    ops::i64_store(vm, 0, l3100, 0u32, l3098)?;
    ops::i64_store(vm, 0, l3100, 8u32, l3099)?;
    vm.set_mapped_i32(g_map, 1043usize, l3100)?;
    l3101 = 2228869i64;
    l3102 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3103 = s_i32_0;
    ops::i64_store(vm, 0, l3103, 0u32, l3101)?;
    ops::i64_store(vm, 0, l3103, 8u32, l3102)?;
    vm.set_mapped_i32(g_map, 1044usize, l3103)?;
    l3104 = 2228870i64;
    l3105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3106 = s_i32_0;
    ops::i64_store(vm, 0, l3106, 0u32, l3104)?;
    ops::i64_store(vm, 0, l3106, 8u32, l3105)?;
    vm.set_mapped_i32(g_map, 1045usize, l3106)?;
    l3107 = 2228871i64;
    l3108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3109 = s_i32_0;
    ops::i64_store(vm, 0, l3109, 0u32, l3107)?;
    ops::i64_store(vm, 0, l3109, 8u32, l3108)?;
    vm.set_mapped_i32(g_map, 1046usize, l3109)?;
    l3110 = 2228872i64;
    vm.deduct_1(host)?;
    l3111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3112 = s_i32_0;
    ops::i64_store(vm, 0, l3112, 0u32, l3110)?;
    ops::i64_store(vm, 0, l3112, 8u32, l3111)?;
    vm.set_mapped_i32(g_map, 1047usize, l3112)?;
    l3113 = 2228873i64;
    l3114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3115 = s_i32_0;
    ops::i64_store(vm, 0, l3115, 0u32, l3113)?;
    ops::i64_store(vm, 0, l3115, 8u32, l3114)?;
    vm.set_mapped_i32(g_map, 1048usize, l3115)?;
    l3116 = 2228874i64;
    l3117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3118 = s_i32_0;
    ops::i64_store(vm, 0, l3118, 0u32, l3116)?;
    ops::i64_store(vm, 0, l3118, 8u32, l3117)?;
    vm.set_mapped_i32(g_map, 1049usize, l3118)?;
    l3119 = 2228875i64;
    l3120 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3121 = s_i32_0;
    ops::i64_store(vm, 0, l3121, 0u32, l3119)?;
    ops::i64_store(vm, 0, l3121, 8u32, l3120)?;
    vm.set_mapped_i32(g_map, 1050usize, l3121)?;
    l3122 = 2228876i64;
    l3123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3124 = s_i32_0;
    ops::i64_store(vm, 0, l3124, 0u32, l3122)?;
    ops::i64_store(vm, 0, l3124, 8u32, l3123)?;
    vm.set_mapped_i32(g_map, 1051usize, l3124)?;
    l3125 = 2228877i64;
    l3126 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3127 = s_i32_0;
    ops::i64_store(vm, 0, l3127, 0u32, l3125)?;
    ops::i64_store(vm, 0, l3127, 8u32, l3126)?;
    vm.set_mapped_i32(g_map, 1052usize, l3127)?;
    l3128 = 2228878i64;
    l3129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3130 = s_i32_0;
    ops::i64_store(vm, 0, l3130, 0u32, l3128)?;
    ops::i64_store(vm, 0, l3130, 8u32, l3129)?;
    vm.set_mapped_i32(g_map, 1053usize, l3130)?;
    l3131 = 2228879i64;
    l3132 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3133 = s_i32_0;
    ops::i64_store(vm, 0, l3133, 0u32, l3131)?;
    ops::i64_store(vm, 0, l3133, 8u32, l3132)?;
    vm.set_mapped_i32(g_map, 1054usize, l3133)?;
    l3134 = 2228880i64;
    l3135 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3136 = s_i32_0;
    ops::i64_store(vm, 0, l3136, 0u32, l3134)?;
    ops::i64_store(vm, 0, l3136, 8u32, l3135)?;
    vm.set_mapped_i32(g_map, 1055usize, l3136)?;
    l3137 = 2228881i64;
    l3138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3139 = s_i32_0;
    ops::i64_store(vm, 0, l3139, 0u32, l3137)?;
    ops::i64_store(vm, 0, l3139, 8u32, l3138)?;
    vm.set_mapped_i32(g_map, 1056usize, l3139)?;
    l3140 = 2228882i64;
    l3141 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3142 = s_i32_0;
    ops::i64_store(vm, 0, l3142, 0u32, l3140)?;
    ops::i64_store(vm, 0, l3142, 8u32, l3141)?;
    vm.set_mapped_i32(g_map, 1057usize, l3142)?;
    l3143 = 2228883i64;
    l3144 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3145 = s_i32_0;
    ops::i64_store(vm, 0, l3145, 0u32, l3143)?;
    ops::i64_store(vm, 0, l3145, 8u32, l3144)?;
    vm.set_mapped_i32(g_map, 1058usize, l3145)?;
    l3146 = 2228884i64;
    l3147 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3148 = s_i32_0;
    ops::i64_store(vm, 0, l3148, 0u32, l3146)?;
    ops::i64_store(vm, 0, l3148, 8u32, l3147)?;
    vm.set_mapped_i32(g_map, 1059usize, l3148)?;
    l3149 = 2228885i64;
    l3150 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3151 = s_i32_0;
    ops::i64_store(vm, 0, l3151, 0u32, l3149)?;
    ops::i64_store(vm, 0, l3151, 8u32, l3150)?;
    vm.set_mapped_i32(g_map, 1060usize, l3151)?;
    l3152 = 2228886i64;
    l3153 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3154 = s_i32_0;
    ops::i64_store(vm, 0, l3154, 0u32, l3152)?;
    ops::i64_store(vm, 0, l3154, 8u32, l3153)?;
    vm.set_mapped_i32(g_map, 1061usize, l3154)?;
    l3155 = 2229136i64;
    l3156 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3157 = s_i32_0;
    ops::i64_store(vm, 0, l3157, 0u32, l3155)?;
    ops::i64_store(vm, 0, l3157, 8u32, l3156)?;
    vm.set_mapped_i32(g_map, 1062usize, l3157)?;
    l3158 = 2229137i64;
    l3159 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3160 = s_i32_0;
    ops::i64_store(vm, 0, l3160, 0u32, l3158)?;
    ops::i64_store(vm, 0, l3160, 8u32, l3159)?;
    vm.set_mapped_i32(g_map, 1063usize, l3160)?;
    l3161 = 2229138i64;
    l3162 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3163 = s_i32_0;
    ops::i64_store(vm, 0, l3163, 0u32, l3161)?;
    ops::i64_store(vm, 0, l3163, 8u32, l3162)?;
    vm.set_mapped_i32(g_map, 1064usize, l3163)?;
    l3164 = 2229139i64;
    l3165 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3166 = s_i32_0;
    ops::i64_store(vm, 0, l3166, 0u32, l3164)?;
    ops::i64_store(vm, 0, l3166, 8u32, l3165)?;
    vm.set_mapped_i32(g_map, 1065usize, l3166)?;
    l3167 = 2229140i64;
    l3168 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3169 = s_i32_0;
    ops::i64_store(vm, 0, l3169, 0u32, l3167)?;
    ops::i64_store(vm, 0, l3169, 8u32, l3168)?;
    vm.set_mapped_i32(g_map, 1066usize, l3169)?;
    l3170 = 2229141i64;
    l3171 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3172 = s_i32_0;
    ops::i64_store(vm, 0, l3172, 0u32, l3170)?;
    ops::i64_store(vm, 0, l3172, 8u32, l3171)?;
    vm.set_mapped_i32(g_map, 1067usize, l3172)?;
    l3173 = 2229142i64;
    l3174 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3175 = s_i32_0;
    ops::i64_store(vm, 0, l3175, 0u32, l3173)?;
    ops::i64_store(vm, 0, l3175, 8u32, l3174)?;
    vm.set_mapped_i32(g_map, 1068usize, l3175)?;
    l3176 = 2229143i64;
    l3177 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3178 = s_i32_0;
    ops::i64_store(vm, 0, l3178, 0u32, l3176)?;
    ops::i64_store(vm, 0, l3178, 8u32, l3177)?;
    vm.set_mapped_i32(g_map, 1069usize, l3178)?;
    l3179 = 2229144i64;
    l3180 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3181 = s_i32_0;
    ops::i64_store(vm, 0, l3181, 0u32, l3179)?;
    ops::i64_store(vm, 0, l3181, 8u32, l3180)?;
    vm.set_mapped_i32(g_map, 1070usize, l3181)?;
    l3182 = 2229145i64;
    l3183 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3184 = s_i32_0;
    ops::i64_store(vm, 0, l3184, 0u32, l3182)?;
    ops::i64_store(vm, 0, l3184, 8u32, l3183)?;
    vm.set_mapped_i32(g_map, 1071usize, l3184)?;
    l3185 = 2229392i64;
    l3186 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3187 = s_i32_0;
    ops::i64_store(vm, 0, l3187, 0u32, l3185)?;
    ops::i64_store(vm, 0, l3187, 8u32, l3186)?;
    vm.set_mapped_i32(g_map, 1072usize, l3187)?;
    l3188 = 2229648i64;
    l3189 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3190 = s_i32_0;
    ops::i64_store(vm, 0, l3190, 0u32, l3188)?;
    ops::i64_store(vm, 0, l3190, 8u32, l3189)?;
    vm.set_mapped_i32(g_map, 1073usize, l3190)?;
    l3191 = 2229649i64;
    l3192 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3193 = s_i32_0;
    ops::i64_store(vm, 0, l3193, 0u32, l3191)?;
    ops::i64_store(vm, 0, l3193, 8u32, l3192)?;
    vm.set_mapped_i32(g_map, 1074usize, l3193)?;
    l3194 = 2229650i64;
    l3195 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3196 = s_i32_0;
    ops::i64_store(vm, 0, l3196, 0u32, l3194)?;
    ops::i64_store(vm, 0, l3196, 8u32, l3195)?;
    vm.set_mapped_i32(g_map, 1075usize, l3196)?;
    l3197 = 2229904i64;
    l3198 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3199 = s_i32_0;
    ops::i64_store(vm, 0, l3199, 0u32, l3197)?;
    ops::i64_store(vm, 0, l3199, 8u32, l3198)?;
    vm.set_mapped_i32(g_map, 1076usize, l3199)?;
    l3200 = 2229905i64;
    l3201 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3202 = s_i32_0;
    ops::i64_store(vm, 0, l3202, 0u32, l3200)?;
    ops::i64_store(vm, 0, l3202, 8u32, l3201)?;
    vm.set_mapped_i32(g_map, 1077usize, l3202)?;
    l3203 = 2229906i64;
    l3204 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3205 = s_i32_0;
    ops::i64_store(vm, 0, l3205, 0u32, l3203)?;
    ops::i64_store(vm, 0, l3205, 8u32, l3204)?;
    vm.set_mapped_i32(g_map, 1078usize, l3205)?;
    vm.set_mapped_i32(g_map, 1079usize, -1i32)?;
    vm.set_mapped_i32(g_map, 1080usize, -1i32)?;
    l3206 = 0i64;
    l3207 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3208 = s_i32_0;
    ops::i64_store(vm, 0, l3208, 0u32, l3206)?;
    ops::i64_store(vm, 0, l3208, 8u32, l3207)?;
    vm.set_mapped_i32(g_map, 1081usize, l3208)?;
    l3209 = 8589934592i64;
    l3210 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3211 = s_i32_0;
    ops::i64_store(vm, 0, l3211, 0u32, l3209)?;
    ops::i64_store(vm, 0, l3211, 8u32, l3210)?;
    vm.set_mapped_i32(g_map, 1082usize, l3211)?;
    vm.deduct_1(host)?;
    l3212 = 12884901887i64;
    l3213 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3214 = s_i32_0;
    ops::i64_store(vm, 0, l3214, 0u32, l3212)?;
    ops::i64_store(vm, 0, l3214, 8u32, l3213)?;
    vm.set_mapped_i32(g_map, 1083usize, l3214)?;
    l3215 = -1i64;
    l3216 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3217 = s_i32_0;
    ops::i64_store(vm, 0, l3217, 0u32, l3215)?;
    ops::i64_store(vm, 0, l3217, 8u32, l3216)?;
    vm.set_mapped_i32(g_map, 1084usize, l3217)?;
    l3218 = 1114112i64;
    l3219 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3220 = s_i32_0;
    ops::i64_store(vm, 0, l3220, 0u32, l3218)?;
    ops::i64_store(vm, 0, l3220, 8u32, l3219)?;
    vm.set_mapped_i32(g_map, 1085usize, l3220)?;
    l3221 = 2228224i64;
    l3222 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3223 = s_i32_0;
    ops::i64_store(vm, 0, l3223, 0u32, l3221)?;
    ops::i64_store(vm, 0, l3223, 8u32, l3222)?;
    vm.set_mapped_i32(g_map, 1086usize, l3223)?;
    l3224 = 3342336i64;
    l3225 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3226 = s_i32_0;
    ops::i64_store(vm, 0, l3226, 0u32, l3224)?;
    ops::i64_store(vm, 0, l3226, 8u32, l3225)?;
    vm.set_mapped_i32(g_map, 1087usize, l3226)?;
    l3227 = 15i64;
    l3228 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3229 = s_i32_0;
    ops::i64_store(vm, 0, l3229, 0u32, l3227)?;
    ops::i64_store(vm, 0, l3229, 8u32, l3228)?;
    vm.set_mapped_i32(g_map, 1088usize, l3229)?;
    l3230 = 1116073i64;
    l3231 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3232 = s_i32_0;
    ops::i64_store(vm, 0, l3232, 0u32, l3230)?;
    ops::i64_store(vm, 0, l3232, 8u32, l3231)?;
    vm.set_mapped_i32(g_map, 1089usize, l3232)?;
    l3233 = 1114111i64;
    l3234 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3235 = s_i32_0;
    ops::i64_store(vm, 0, l3235, 0u32, l3233)?;
    ops::i64_store(vm, 0, l3235, 8u32, l3234)?;
    vm.set_mapped_i32(g_map, 1090usize, l3235)?;
    l3236 = 55296i64;
    l3237 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3238 = s_i32_0;
    ops::i64_store(vm, 0, l3238, 0u32, l3236)?;
    ops::i64_store(vm, 0, l3238, 8u32, l3237)?;
    vm.set_mapped_i32(g_map, 1091usize, l3238)?;
    l3239 = 57343i64;
    l3240 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3241 = s_i32_0;
    ops::i64_store(vm, 0, l3241, 0u32, l3239)?;
    ops::i64_store(vm, 0, l3241, 8u32, l3240)?;
    vm.set_mapped_i32(g_map, 1092usize, l3241)?;
    l3242 = 8590029659i64;
    l3243 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3244 = s_i32_0;
    ops::i64_store(vm, 0, l3244, 0u32, l3242)?;
    ops::i64_store(vm, 0, l3244, 8u32, l3243)?;
    vm.set_mapped_i32(g_map, 1093usize, l3244)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_c1d1e315a1d9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_ge_u(l0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_7: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_8: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_12: {
                if ops::i32_ge_u(l0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_15: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_17: {
                if ops::i32_ge_u(l0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 17usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 18usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_19: {
                        if ops::i32_ge_u(l0, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 19usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 20usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_21: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 21usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_22: {
                if ops::i32_ge_u(l0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 22usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 23usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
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
    s_i32_1 = vm.get_mapped_i32(g_map, 24usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_25: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 25usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_26: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 26usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
                }
            }
        }
    }
    l7 = s_i32_0;
    return Ok(l7);
    }

    #[inline(never)]
    pub fn f_2e175cfd2438(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_3: {
                        if ops::i32_ge_u(l0, s_i32_1) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l1 = 1i32;
            return Ok(l1);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_5: {
        if ops::i32_eq(l0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_6: {
                if ops::i32_eq(l0, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l0, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_8: {
                                if ops::i32_eq(l0, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
                                }
                            }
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
    pub fn f_92defd2c8a24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_ge_u(l0, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_le_u(l0, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_ge_u(l0, s_i32_1) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_le_u(l0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l0, s_i32_1);
                }
            }
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_2e367e131bdc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 65i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, 90i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l2 = ops::i32_and(ops::i32_add(l2, 32i32), 255i32);
        } else {
        }
    }
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, 65i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, 90i32, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l3 = ops::i32_and(ops::i32_add(l3, 32i32), 255i32);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_2cbd5487bc41(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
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
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 1114111i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                } else {
                    s_i32_0 = l7;
                }
            }
            l8 = s_i32_0;
            l9 = 0i32;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            l12 = l11;
            l13 = 0i64;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i64_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l5)?;
            ops::i32_store(vm, 0, l17, 4u32, l8)?;
            ops::i32_store(vm, 0, l17, 8u32, l9)?;
            ops::i32_store(vm, 0, l17, 12u32, l12)?;
            ops::i32_store(vm, 0, l17, 16u32, l16)?;
            s_i32_0 = l17;
        } else {
            l18 = 2228223i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l20, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l21 = 1114112i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l23, host)?;
                    l24 = s_i32_0;
                    l25 = 1i32;
                    l26 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
                    l27 = s_i32_0;
                    l28 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                        } else {
                            s_i32_0 = l28;
                        }
                    }
                    l29 = s_i32_0;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l30)?;
                    l32 = l31;
                    l33 = 0i64;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l25)?;
                    ops::i32_store(vm, 0, l37, 4u32, l26)?;
                    ops::i32_store(vm, 0, l37, 8u32, l29)?;
                    ops::i32_store(vm, 0, l37, 12u32, l32)?;
                    ops::i32_store(vm, 0, l37, 16u32, l36)?;
                    s_i32_0 = l37;
                } else {
                    l38 = 3342335i64;
                    l39 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l40 = s_i32_1;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l40, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l41 = 2228224i64;
                            l42 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l43 = s_i32_1;
                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l1, l43, host)?;
                            l44 = s_i32_0;
                            l45 = 2i32;
                            l46 = 0i32;
                            l47 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l44, host)?;
                            l48 = s_i32_0;
                            l49 = 0i32;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l48, 0u32)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                                } else {
                                    s_i32_0 = l49;
                                }
                            }
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, l50)?;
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
                            ops::i32_store(vm, 0, l57, 0u32, l45)?;
                            ops::i32_store(vm, 0, l57, 4u32, l46)?;
                            ops::i32_store(vm, 0, l57, 8u32, l47)?;
                            ops::i32_store(vm, 0, l57, 12u32, l52)?;
                            ops::i32_store(vm, 0, l57, 16u32, l56)?;
                            s_i32_0 = l57;
                        } else {
                            l58 = 3i32;
                            l59 = 0i32;
                            l60 = 0i32;
                            l61 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, l61)?;
                            l63 = l62;
                            l64 = l1;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, l58)?;
                            ops::i32_store(vm, 0, l65, 4u32, l59)?;
                            ops::i32_store(vm, 0, l65, 8u32, l60)?;
                            ops::i32_store(vm, 0, l65, 12u32, l63)?;
                            ops::i32_store(vm, 0, l65, 16u32, l64)?;
                            s_i32_0 = l65;
                        }
                    }
                }
            }
        }
    }
    l66 = s_i32_0;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_d80fdede095e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = 1114111i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    let __t0 = s_i32_0;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d80fdede095e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d80fdede095e_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_277cb44041a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            l4 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_946613f73e82(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            l4 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l6)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_b9ce76c70f81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            l4 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l7)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l6)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_78b7f76e460f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 3i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            l4 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            l7 = 0i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l6)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_14486b61afd1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l2, host)?;
            l4 = s_i32_0;
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = l6;
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l7 = s_i32_0;
            l8 = 0i32;
            l9 = 0i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = 5i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l8)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store8(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_624323577f60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_gt_u(l0, 1114111i32) != 0 {
            l1 = 0i32;
            l2 = 0i64;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            l6 = 10i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l1)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l9 = s_i32_0;
            l10 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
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
    pub fn f_69a671db8554(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_gt_u(l0, 1114111i32) != 0 {
            l1 = 0i32;
            l2 = 0i64;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            l6 = 8i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l1)?;
            ops::i32_store(vm, 0, l7, 4u32, l5)?;
            ops::i32_store8(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 1i32;
            l9 = 1114112i64;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i64_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l11, s_i32_1, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 0i32;
                    l14 = 0i64;
                    l15 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l16 = s_i32_0;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = l16;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 8u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l13)?;
                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                    ops::i32_store8(vm, 0, l19, 8u32, l18)?;
                    l20 = l19;
                    return Ok(l20);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l21 = s_i32_0;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l8)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i32_store8(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_0183d77b7d63_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 2228224i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l3, s_i32_1, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_0183d77b7d63(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0183d77b7d63_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_779cd80c722b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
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
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            l9 = l8;
            return Ok(l9);
        } else {
        }
    }
    l10 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l12 = 0i32;
                    l13 = 0i64;
                    l14 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_0;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l17 = s_i32_0;
                    ops::i32_store(vm, 0, l17, 0u32, l12)?;
                    ops::i32_store(vm, 0, l17, 4u32, l16)?;
                    l18 = l17;
                    return Ok(l18);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    l19 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l19, host)?;
                    l20 = s_i32_0;
                    l21 = 48i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, l23, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l24 = 57i64;
                            l25 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l26 = s_i32_1;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l26, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l27 = 0i32;
                            l28 = 0i64;
                            l29 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l30 = s_i32_0;
                            ops::i64_store(vm, 0, l30, 0u32, l28)?;
                            ops::i64_store(vm, 0, l30, 8u32, l29)?;
                            l31 = l30;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l27)?;
                            ops::i32_store(vm, 0, l32, 4u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        } else {
                        }
                    }
                }
            }
            l10 = ops::i64_add(l10, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l35 = 0i64;
    l36 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    l34 = l37;
    l38 = l1;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l38, l2)) != 0 {
                break 'blk_7;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l38, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_9: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l40 = 0i32;
                    l41 = 0i64;
                    l42 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l43 = s_i32_0;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l40)?;
                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                    l46 = l45;
                    return Ok(l46);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l47 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l47, host)?;
                    l48 = 48i64;
                    l49 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_1;
                    ops::i64_store(vm, 0, l50, 0u32, l48)?;
                    ops::i64_store(vm, 0, l50, 8u32, l49)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l50, host)?;
                    l51 = s_i32_0;
                    l52 = 10i64;
                    l53 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l54 = s_i32_1;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l34, l54, host)?;
                    l55 = s_i32_0;
                    l56 = l55;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 8u32)?;
                            l57 = s_i32_0;
                            l58 = 1i32;
                            l59 = 0i64;
                            l60 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l61 = s_i32_0;
                            ops::i64_store(vm, 0, l61, 0u32, l59)?;
                            ops::i64_store(vm, 0, l61, 8u32, l60)?;
                            l62 = l61;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store(vm, 0, l63, 0u32, l58)?;
                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
                            l64 = l63;
                            return Ok(l64);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l65, l51, host)?;
                            l66 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_11: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l66, 8u32)?;
                                    l67 = s_i32_0;
                                    l68 = 1i32;
                                    l69 = 0i64;
                                    l70 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i64_store(vm, 0, l71, 0u32, l69)?;
                                    ops::i64_store(vm, 0, l71, 8u32, l70)?;
                                    l72 = l71;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, l68)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                                    l74 = l73;
                                    return Ok(l74);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                                    l75 = s_i32_0;
                                    l34 = l75;
                                }
                            }
                        }
                    }
                }
            }
            l38 = ops::i64_add(l38, 1i64);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    l76 = 2i32;
    l77 = l34;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, l76)?;
    ops::i32_store(vm, 0, l78, 4u32, l77)?;
    l79 = l78;
    return Ok(l79);
    }

    #[inline(never)]
    pub fn f_6a5b733dfe02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l3)?;
            ops::i32_store(vm, 0, l5, 4u32, l4)?;
            l6 = l5;
            return Ok(l6);
        } else {
        }
    }
    l7 = l1;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l9 = 0i32;
                    l10 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l11 = s_i32_0;
                    ops::i32_store(vm, 0, l11, 0u32, l9)?;
                    ops::i32_store(vm, 0, l11, 4u32, l10)?;
                    l12 = l11;
                    return Ok(l12);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l13, host)?;
                    l14 = s_i32_0;
                    l15 = 48i64;
                    l16 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l17 = s_i32_1;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l17, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l18 = 57i64;
                            l19 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l20 = s_i32_1;
                            ops::i64_store(vm, 0, l20, 0u32, l18)?;
                            ops::i64_store(vm, 0, l20, 8u32, l19)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l20, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l21 = s_i32_0;
                    l22 = 97i64;
                    l23 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l24 = s_i32_1;
                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l24, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l25 = 102i64;
                            l26 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l27 = s_i32_1;
                            ops::i64_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l27, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l28 = s_i32_0;
                    'blk_7: {
                        if l21 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l28;
                        }
                    }
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l29 = 0i32;
                            l30 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l31 = s_i32_0;
                            ops::i32_store(vm, 0, l31, 0u32, l29)?;
                            ops::i32_store(vm, 0, l31, 4u32, l30)?;
                            l32 = l31;
                            return Ok(l32);
                        } else {
                        }
                    }
                }
            }
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l33 = 0i32;
    l34 = l1;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l34, l2)) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l34, host)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
            'blk_11: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l36 = 0i32;
                    l37 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l36)?;
                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                    l39 = l38;
                    return Ok(l39);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l40, host)?;
                    l41 = s_i32_0;
                    l42 = 57i64;
                    l43 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l44 = s_i32_1;
                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l41, l44, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l45 = 48i64;
                            l46 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l47, host)?;
                        } else {
                            l48 = 87i64;
                            l49 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l50 = s_i32_1;
                            ops::i64_store(vm, 0, l50, 0u32, l48)?;
                            ops::i64_store(vm, 0, l50, 8u32, l49)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l41, l50, host)?;
                        }
                    }
                    l51 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l51, host)?;
                    l52 = s_i32_0;
                    l53 = 0i32;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                        } else {
                            s_i32_0 = l53;
                        }
                    }
                    l54 = s_i32_0;
                    l55 = l33;
                    l56 = 16i32;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, ops::i64_extend_i32_u(l55), ops::i64_extend_i32_u(l56), host)?;
                    l57 = s_i64_0;
                    'blk_14: {
                        if ops::i64_le_u(l57, 4294967295i64) != 0 {
                            l58 = 1i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l57, host)?;
                            l59 = s_i32_0;
                            l60 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l61 = s_i32_0;
                            ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                            ops::i32_store(vm, 0, l61, 4u32, l59)?;
                            ops::i32_store8(vm, 0, l61, 8u32, l60)?;
                            s_i32_0 = l61;
                        } else {
                            l62 = 0i32;
                            l63 = 0i32;
                            l64 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store8(vm, 0, l65, 0u32, l62)?;
                            ops::i32_store(vm, 0, l65, 4u32, l63)?;
                            ops::i32_store8(vm, 0, l65, 8u32, l64)?;
                            s_i32_0 = l65;
                        }
                    }
                    l66 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                    'blk_15: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 8u32)?;
                            l67 = s_i32_0;
                            l68 = 1i32;
                            l69 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l68)?;
                            ops::i32_store(vm, 0, l70, 4u32, l69)?;
                            l71 = l70;
                            return Ok(l71);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                            l72 = s_i32_0;
                            l73 = l72;
                            l74 = l54;
                            l75 = ops::i32_add(l73, l74);
                            'blk_16: {
                                if ops::i32_ge_u(l75, l73) != 0 {
                                    l76 = 1i32;
                                    l77 = l75;
                                    l78 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store8(vm, 0, l79, 0u32, l76)?;
                                    ops::i32_store(vm, 0, l79, 4u32, l77)?;
                                    ops::i32_store8(vm, 0, l79, 8u32, l78)?;
                                    s_i32_0 = l79;
                                } else {
                                    l80 = 0i32;
                                    l81 = 0i32;
                                    l82 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store8(vm, 0, l83, 0u32, l80)?;
                                    ops::i32_store(vm, 0, l83, 4u32, l81)?;
                                    ops::i32_store8(vm, 0, l83, 8u32, l82)?;
                                    s_i32_0 = l83;
                                }
                            }
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 8u32)?;
                                    l85 = s_i32_0;
                                    l86 = 1i32;
                                    l87 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, l86)?;
                                    ops::i32_store(vm, 0, l88, 4u32, l87)?;
                                    l89 = l88;
                                    return Ok(l89);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                                    l90 = s_i32_0;
                                    l33 = l90;
                                }
                            }
                        }
                    }
                }
            }
            l34 = ops::i64_add(l34, 1i64);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    l91 = 2i32;
    l92 = l33;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, l91)?;
    ops::i32_store(vm, 0, l93, 4u32, l92)?;
    l94 = l93;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_6d0e7c9d7845(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l1, host)?;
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
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    l16 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l2, l16, host)?;
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_0a9a4785c60a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 48i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l8, 16u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 40i64, host)?;
    l10 = s_i32_0;
    l11 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l12 = 0i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l11, l14, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l15 = 10i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l17, host)?;
            l18 = s_i32_0;
            l19 = 0i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            s_i32_0 = ops::i32_load8_u(vm, 0, l18, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
                } else {
                    s_i32_0 = l22;
                }
            }
            l23 = s_i32_0;
            l24 = 48i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l26, l23, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l10, s_i32_1, host)?;
            l27 = 10i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l11, l29, host)?;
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
            l11 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 11usize, __t0);
    }

    #[inline(never)]
    pub fn f_0a9a4785c60a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0a9a4785c60a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ef8b50543f8d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eq(l0, 0i32) != 0 {
            l1 = 48i64;
            l2 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l3 = s_i32_0;
            ops::i64_store(vm, 0, l3, 0u32, l1)?;
            ops::i64_store(vm, 0, l3, 8u32, l2)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            l6 = l5;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_gt_u(l8, 0i32)) != 0 {
                break 'blk_2;
            }
            l9 = ops::i32_and(l8, 15i32);
            'blk_4: {
                if ops::i32_lt_u(l9, 10i32) != 0 {
                    s_i32_0 = ops::i32_add(48i32, l9);
                } else {
                    s_i32_0 = ops::i32_add(87i32, l9);
                }
            }
            l10 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l10, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
            l11 = l8;
            l12 = 16i32;
            'blk_5: {
                if ops::i32_eq(l12, 0i32) != 0 {
                    l13 = 0i32;
                    l14 = 0i32;
                    l15 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                    ops::i32_store(vm, 0, l16, 4u32, l14)?;
                    ops::i32_store8(vm, 0, l16, 8u32, l15)?;
                    s_i32_0 = l16;
                } else {
                    l17 = 1i32;
                    s_i32_0 = ops::i32_div_u(l11, l12)?;
                    l18 = s_i32_0;
                    l19 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                    ops::i32_store(vm, 0, l20, 4u32, l18)?;
                    ops::i32_store8(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = l20;
                }
            }
            l21 = s_i32_0;
            l22 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                } else {
                    s_i32_0 = l22;
                }
            }
            l8 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_ef8b50543f8d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ef8b50543f8d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_5d83dd576e51(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i32_0;
    l2 = l1;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, l4)?;
            l6 = l5;
            l7 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = 102i64;
            l11 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_1;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l12, host)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l13 = 0i32;
                    l14 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l14)?;
                    l16 = l15;
                    l17 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store8(vm, 0, l18, 0u32, l13)?;
                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
                    s_i32_0 = l18;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                    l19 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l20 = 0i32;
                            l21 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l22 = s_i32_0;
                            ops::i32_store(vm, 0, l22, 0u32, l21)?;
                            l23 = l22;
                            l24 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l25 = s_i32_0;
                            ops::i32_store8(vm, 0, l25, 0u32, l20)?;
                            ops::i32_store(vm, 0, l25, 4u32, l23)?;
                            ops::i32_store8(vm, 0, l25, 8u32, l24)?;
                            s_i32_0 = l25;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l26 = 0i32;
                                    l27 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i32_store(vm, 0, l28, 0u32, l27)?;
                                    l29 = l28;
                                    l30 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l31 = s_i32_0;
                                    ops::i32_store8(vm, 0, l31, 0u32, l26)?;
                                    ops::i32_store(vm, 0, l31, 4u32, l29)?;
                                    ops::i32_store8(vm, 0, l31, 8u32, l30)?;
                                    s_i32_0 = l31;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                                    l32 = s_i32_0;
                                    l33 = 1114111i64;
                                    l34 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l35 = s_i32_1;
                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l35, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l36 = 0i32;
                                            l37 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l38 = s_i32_0;
                                            ops::i32_store(vm, 0, l38, 0u32, l37)?;
                                            l39 = l38;
                                            l40 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l41 = s_i32_0;
                                            ops::i32_store8(vm, 0, l41, 0u32, l36)?;
                                            ops::i32_store(vm, 0, l41, 4u32, l39)?;
                                            ops::i32_store8(vm, 0, l41, 8u32, l40)?;
                                            s_i32_0 = l41;
                                        } else {
                                            l42 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l32, host)?;
                                            l43 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l44 = 0i32;
                                                    l45 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l46 = s_i32_0;
                                                    ops::i32_store(vm, 0, l46, 0u32, l45)?;
                                                    l47 = l46;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 8u32)?;
                                                    l48 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l49 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l49, 0u32, l44)?;
                                                    ops::i32_store(vm, 0, l49, 4u32, l47)?;
                                                    ops::i32_store8(vm, 0, l49, 8u32, l48)?;
                                                    l50 = l49;
                                                    return Ok(l50);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            l51 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l52 = s_i32_0;
                                            ops::i32_store(vm, 0, l52, 0u32, l51)?;
                                            l53 = l52;
                                            l54 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l55 = s_i32_0;
                                            ops::i32_store8(vm, 0, l55, 0u32, l42)?;
                                            ops::i32_store(vm, 0, l55, 4u32, l53)?;
                                            ops::i32_store8(vm, 0, l55, 8u32, l54)?;
                                            s_i32_0 = l55;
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
    l56 = s_i32_0;
    return Ok(l56);
    }

    #[inline(never)]
    pub fn f_674b7c311096_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 102i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l7, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 5usize, __t0);
    }

    #[inline(never)]
    pub fn f_674b7c311096(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_674b7c311096_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_39e42491238e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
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
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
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
    let mut l56: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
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
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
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
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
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
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l2 = 0i32;
            l3 = 0i64;
            l4 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            l6 = l5;
            l7 = 6i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l2)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store8(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            l11 = 102i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l13, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l15 = 0i32;
                            l16 = 0i64;
                            l17 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_0;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            l19 = l18;
                            l20 = 6i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l15)?;
                            ops::i32_store(vm, 0, l21, 4u32, l19)?;
                            ops::i32_store8(vm, 0, l21, 8u32, l20)?;
                            s_i32_0 = l21;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    l22 = 0i32;
                                    l23 = 0i64;
                                    l24 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l25 = s_i32_0;
                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                    l26 = l25;
                                    l27 = 9i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l28 = s_i32_0;
                                    ops::i32_store8(vm, 0, l28, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l28, 4u32, l26)?;
                                    ops::i32_store8(vm, 0, l28, 8u32, l27)?;
                                    s_i32_0 = l28;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                                    l29 = s_i32_0;
                                    l30 = 1114111i64;
                                    l31 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l32 = s_i32_1;
                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l29, l32, host)?;
                                    'blk_5: {
                                        if s_i32_0 != 0 {
                                            l33 = 0i32;
                                            l34 = 0i64;
                                            l35 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l36 = s_i32_0;
                                            ops::i64_store(vm, 0, l36, 0u32, l34)?;
                                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                                            l37 = l36;
                                            l38 = 9i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l39 = s_i32_0;
                                            ops::i32_store8(vm, 0, l39, 0u32, l33)?;
                                            ops::i32_store(vm, 0, l39, 4u32, l37)?;
                                            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
                                            s_i32_0 = l39;
                                        } else {
                                            l40 = 1i32;
                                            l41 = 2228224i64;
                                            l42 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l43 = s_i32_0;
                                            ops::i64_store(vm, 0, l43, 0u32, l41)?;
                                            ops::i64_store(vm, 0, l43, 8u32, l42)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l43, l29, host)?;
                                            l44 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l45 = 0i32;
                                                    l46 = 0i64;
                                                    l47 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l48 = s_i32_0;
                                                    ops::i64_store(vm, 0, l48, 0u32, l46)?;
                                                    ops::i64_store(vm, 0, l48, 8u32, l47)?;
                                                    l49 = l48;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 8u32)?;
                                                    l50 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l51 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l51, 0u32, l45)?;
                                                    ops::i32_store(vm, 0, l51, 4u32, l49)?;
                                                    ops::i32_store8(vm, 0, l51, 8u32, l50)?;
                                                    l52 = l51;
                                                    return Ok(l52);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                            l53 = s_i32_0;
                                            l54 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l55 = s_i32_0;
                                            ops::i32_store8(vm, 0, l55, 0u32, l40)?;
                                            ops::i32_store(vm, 0, l55, 4u32, l53)?;
                                            ops::i32_store8(vm, 0, l55, 8u32, l54)?;
                                            s_i32_0 = l55;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    l56 = 117i64;
                    l57 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_1;
                    ops::i64_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l58, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, 1i64, host)?;
                            l59 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    l60 = 0i32;
                                    l61 = 0i64;
                                    l62 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                                    l64 = l63;
                                    l65 = 6i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store8(vm, 0, l66, 0u32, l60)?;
                                    ops::i32_store(vm, 0, l66, 4u32, l64)?;
                                    ops::i32_store8(vm, 0, l66, 8u32, l65)?;
                                    s_i32_0 = l66;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            l67 = 0i32;
                                            l68 = 0i64;
                                            l69 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l70 = s_i32_0;
                                            ops::i64_store(vm, 0, l70, 0u32, l68)?;
                                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                                            l71 = l70;
                                            l72 = 10i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l73 = s_i32_0;
                                            ops::i32_store8(vm, 0, l73, 0u32, l67)?;
                                            ops::i32_store(vm, 0, l73, 4u32, l71)?;
                                            ops::i32_store8(vm, 0, l73, 8u32, l72)?;
                                            s_i32_0 = l73;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                            l74 = s_i32_0;
                                            'blk_10: {
                                                if ops::i32_gt_u(l74, 1114111i32) != 0 {
                                                    l75 = 0i32;
                                                    l76 = 0i64;
                                                    l77 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l78 = s_i32_0;
                                                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                                                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                                                    l79 = l78;
                                                    l80 = 10i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l81 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l81, 0u32, l75)?;
                                                    ops::i32_store(vm, 0, l81, 4u32, l79)?;
                                                    ops::i32_store8(vm, 0, l81, 8u32, l80)?;
                                                    s_i32_0 = l81;
                                                } else {
                                                    l82 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l74, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                    l83 = s_i32_0;
                                                    l84 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l85 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l85, 0u32, l82)?;
                                                    ops::i32_store(vm, 0, l85, 4u32, l83)?;
                                                    ops::i32_store8(vm, 0, l85, 8u32, l84)?;
                                                    s_i32_0 = l85;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            l86 = 108i64;
                            l87 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l88 = s_i32_1;
                            ops::i64_store(vm, 0, l88, 0u32, l86)?;
                            ops::i64_store(vm, 0, l88, 8u32, l87)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l10, l88, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 1i64, host)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            l90 = 0i32;
                                            l91 = 0i64;
                                            l92 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l93 = s_i32_0;
                                            ops::i64_store(vm, 0, l93, 0u32, l91)?;
                                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                                            l94 = l93;
                                            l95 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l96 = s_i32_0;
                                            ops::i32_store8(vm, 0, l96, 0u32, l90)?;
                                            ops::i32_store(vm, 0, l96, 4u32, l94)?;
                                            ops::i32_store8(vm, 0, l96, 8u32, l95)?;
                                            s_i32_0 = l96;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
                                            'blk_13: {
                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                    l97 = 0i32;
                                                    l98 = 0i64;
                                                    l99 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l100 = s_i32_0;
                                                    ops::i64_store(vm, 0, l100, 0u32, l98)?;
                                                    ops::i64_store(vm, 0, l100, 8u32, l99)?;
                                                    l101 = l100;
                                                    l102 = 5i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l103 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l103, 0u32, l97)?;
                                                    ops::i32_store(vm, 0, l103, 4u32, l101)?;
                                                    ops::i32_store8(vm, 0, l103, 8u32, l102)?;
                                                    s_i32_0 = l103;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
                                                    l104 = s_i32_0;
                                                    l105 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l104, host)?;
                                                    l106 = s_i32_0;
                                                    l107 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l108 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l108, 0u32, l105)?;
                                                    ops::i32_store(vm, 0, l108, 4u32, l106)?;
                                                    ops::i32_store8(vm, 0, l108, 8u32, l107)?;
                                                    s_i32_0 = l108;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, 0i64, host)?;
                                    l109 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
                                    'blk_14: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            l110 = 0i32;
                                            l111 = 0i64;
                                            l112 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l113 = s_i32_0;
                                            ops::i64_store(vm, 0, l113, 0u32, l111)?;
                                            ops::i64_store(vm, 0, l113, 8u32, l112)?;
                                            l114 = l113;
                                            l115 = 6i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l116 = s_i32_0;
                                            ops::i32_store8(vm, 0, l116, 0u32, l110)?;
                                            ops::i32_store(vm, 0, l116, 4u32, l114)?;
                                            ops::i32_store8(vm, 0, l116, 8u32, l115)?;
                                            s_i32_0 = l116;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l109, 0u32)?;
                                            'blk_15: {
                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                    l117 = 0i32;
                                                    l118 = 0i64;
                                                    l119 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l120 = s_i32_0;
                                                    ops::i64_store(vm, 0, l120, 0u32, l118)?;
                                                    ops::i64_store(vm, 0, l120, 8u32, l119)?;
                                                    l121 = l120;
                                                    l122 = 8i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l123 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l123, 0u32, l117)?;
                                                    ops::i32_store(vm, 0, l123, 4u32, l121)?;
                                                    ops::i32_store8(vm, 0, l123, 8u32, l122)?;
                                                    s_i32_0 = l123;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l109, 4u32)?;
                                                    l124 = s_i32_0;
                                                    l125 = 1114111i64;
                                                    l126 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l127 = s_i32_1;
                                                    ops::i64_store(vm, 0, l127, 0u32, l125)?;
                                                    ops::i64_store(vm, 0, l127, 8u32, l126)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l124, l127, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l128 = 0i32;
                                                            l129 = 0i64;
                                                            l130 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l131 = s_i32_0;
                                                            ops::i64_store(vm, 0, l131, 0u32, l129)?;
                                                            ops::i64_store(vm, 0, l131, 8u32, l130)?;
                                                            l132 = l131;
                                                            l133 = 8i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l134 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l134, 0u32, l128)?;
                                                            ops::i32_store(vm, 0, l134, 4u32, l132)?;
                                                            ops::i32_store8(vm, 0, l134, 8u32, l133)?;
                                                            s_i32_0 = l134;
                                                        } else {
                                                            l135 = 1i32;
                                                            l136 = 1114112i64;
                                                            l137 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l138 = s_i32_0;
                                                            ops::i64_store(vm, 0, l138, 0u32, l136)?;
                                                            ops::i64_store(vm, 0, l138, 8u32, l137)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l138, l124, host)?;
                                                            l139 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l139, 0u32)?;
                                                            'blk_17: {
                                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                                    l140 = 0i32;
                                                                    l141 = 0i64;
                                                                    l142 = 0i64;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                    l143 = s_i32_0;
                                                                    ops::i64_store(vm, 0, l143, 0u32, l141)?;
                                                                    ops::i64_store(vm, 0, l143, 8u32, l142)?;
                                                                    l144 = l143;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l139, 8u32)?;
                                                                    l145 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                                    l146 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l146, 0u32, l140)?;
                                                                    ops::i32_store(vm, 0, l146, 4u32, l144)?;
                                                                    ops::i32_store8(vm, 0, l146, 8u32, l145)?;
                                                                    l147 = l146;
                                                                    return Ok(l147);
                                                                } else {
                                                                }
                                                            }
                                                            s_i32_0 = ops::i32_load(vm, 0, l139, 4u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
                                                            l148 = s_i32_0;
                                                            l149 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l150 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l150, 0u32, l135)?;
                                                            ops::i32_store(vm, 0, l150, 4u32, l148)?;
                                                            ops::i32_store8(vm, 0, l150, 8u32, l149)?;
                                                            s_i32_0 = l150;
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
    l151 = s_i32_0;
    return Ok(l151);
    }

    #[inline(never)]
    pub fn f_32eeb58b33eb_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            l3 = 117i64;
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
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                    l8 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
                            l9 = s_i32_0;
                            l10 = 102i64;
                            l11 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l12 = s_i32_0;
                            ops::i64_store(vm, 0, l12, 0u32, l10)?;
                            ops::i64_store(vm, 0, l12, 8u32, l11)?;
                            l13 = l12;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l14, 16u32, l13)?;
                            s_i32_1 = ops::i32_load(vm, 0, l9, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_1, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, s_i32_1, host)?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
                            l15 = s_i32_0;
                            l16 = 108i64;
                            l17 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l18 = s_i32_0;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            l19 = l18;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                            l20 = s_i32_0;
                            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                            ops::i32_store(vm, 0, l20, 4u32, 1i32)?;
                            ops::i32_store(vm, 0, l20, 8u32, 1i32)?;
                            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                            ops::i32_store(vm, 0, l20, 16u32, l19)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, s_i32_1, host)?;
                        }
                    }
                }
            }
        }
    }
    l21 = s_i32_0;
    let __t0 = l21;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 7usize, __t0);
    }

    #[inline(never)]
    pub fn f_32eeb58b33eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_32eeb58b33eb_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ff549a208b37(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l2, 16u32, l1)?;
    l3 = l2;
    return Ok(l3);
    }

    #[inline(never)]
    pub fn f_47accd0da995(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l2)?;
            ops::i32_store(vm, 0, l5, 4u32, l3)?;
            ops::i32_store8(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = l5;
        } else {
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 4i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l6)?;
            ops::i32_store(vm, 0, l10, 4u32, l8)?;
            ops::i32_store8(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_4907ab3a3b02_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    let __t0 = l1;
    let __t1 = l0;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_4907ab3a3b02(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4907ab3a3b02_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6475fa024a46(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    l2 = l1;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_1;
            }
            'blk_3: {
                if ops::i64_gt_u(l5, 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, l2, host)?;
                } else {
                }
            }
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l3, l5, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l4, s_i32_1, host)?;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    l6 = s_i32_0;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_bf8c929a0c0b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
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
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        } else {
            s_i32_0 = l2;
        }
    }
    l16 = s_i32_0;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_9213231b1a98(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store8(vm, 0, l7, 1u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 1u32)?;
            l12 = s_i32_0;
            s_i32_0 = l12;
        } else {
            s_i32_0 = l2;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_13380c453510(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
            s_i32_0 = ops::i32_load8_u(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 1i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, ops::i32_and(l6, 255i32), host)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        l8 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l1, l8, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l7, 8u32)?;
                        l9 = s_i32_0;
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_fdd54a07dc94(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ne(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_2;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l7, host)?;
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_3;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, l4, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l11 = 0i32;
                    return Ok(l11);
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l12 = 1i32;
    return Ok(l12);
    }

    #[inline(never)]
    pub fn f_cd08df52955e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_ne(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l3 = 0i32;
            return Ok(l3);
        } else {
        }
    }
    l4 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l4, 0i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l1, l4, 0i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l5 = 0i32;
                    return Ok(l5);
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l6 = 1i32;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_10b9df16690c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            return Ok(l2);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l3 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l3, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_68399f191b75(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l1 = s_i32_0;
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_b929a22c04da(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_1;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 17i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l4, 16u32, 48i32)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    l6 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 40i64, host)?;
    l7 = s_i32_0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l8 = 0i64;
            l9 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_1;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = 10i64;
            l12 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l13 = s_i32_1;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l13, host)?;
            l14 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                    l15 = s_i32_0;
                    s_i32_0 = l15;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 8u32)?;
                    l16 = s_i32_0;
                    l17 = 0i64;
                    l18 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = l19;
                }
            }
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 1u32)?;
                    l22 = s_i32_0;
                    s_i32_0 = ops::i32_and(ops::i32_add(48i32, l22), 255i32);
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 2u32)?;
                    l23 = s_i32_0;
                    s_i32_0 = 48i32;
                }
            }
            l24 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l7, l24, host)?;
            l25 = 10i64;
            l26 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l27 = s_i32_1;
            ops::i64_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l6, l27, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = l29;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 8u32)?;
                    l30 = s_i32_0;
                    l31 = 0i64;
                    l32 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l33 = s_i32_0;
                    ops::i64_store(vm, 0, l33, 0u32, l31)?;
                    ops::i64_store(vm, 0, l33, 8u32, l32)?;
                    s_i32_0 = l33;
                }
            }
            l6 = s_i32_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l7, host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
    l36 = ops::i64_extend_i32_u(s_i32_0);
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l36, 0i64)) != 0 {
                break 'blk_7;
            }
            l36 = ops::i64_sub(l36, 1i64);
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l34, l36, 48i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l35, s_i32_1, host)?;
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l35, host)?;
    l37 = s_i32_0;
    return Ok(l37);
    }

    #[inline(never)]
    pub fn f_82f74da807e0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    l2 = 3342336i64;
    l3 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l4 = s_i32_1;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 24i64, host)?;
            l5 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l5, 108i32, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
            l6 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l6));
        } else {
        }
    }
    l7 = 2228224i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 10i64, host)?;
            l10 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l10, 102i32, host)?;
            l11 = 2228224i64;
            l12 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_2;
            ops::i64_store(vm, 0, l13, 0u32, l11)?;
            ops::i64_store(vm, 0, l13, 8u32, l12)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l13, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
            l14 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
        }
    }
    l15 = 1114112i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l1, l17, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l18 = 1114112i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l1, l20, host)?;
            let __t0 = s_i32_0;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 6usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 12i64, host)?;
    l21 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l21, 117i32, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l21, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l21, host)?;
    l22 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l22));
    }

    #[inline(never)]
    pub fn f_82f74da807e0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_82f74da807e0_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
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
    pub fn f_2db8e1ab4828(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l1 = ops::i64_and(s_i64_0, 63i64);
    return Ok(l1);
    }

    #[inline(never)]
    pub fn f_ddef7396f086(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, ops::i32_add(l0, 16i32))?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 12u32, 1i32)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l1, host)?;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_d9a21be549c4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l2, l3, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i32_store(vm, 0, l6, 4u32, l5)?;
            s_i32_0 = l6;
        } else {
            l7 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l7)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            s_i32_0 = l10;
        }
    }
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = l12;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            s_i32_0 = l13;
        }
    }
    l14 = s_i32_0;
    let __t0 = l14;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_d9a21be549c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d9a21be549c4_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_9f4c4c0374ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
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
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = l0;
    l4 = l2;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = l13;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l16 = l0;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l17, l15, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, l1, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 64i64, host)?;
    l18 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l18, l0, host)?;
    l19 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
    l20 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 9usize, l18, l19, l20, host)?;
            l21 = 1i32;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i32_store8(vm, 0, l23, 1u32, l22)?;
            s_i32_0 = l23;
        } else {
            l24 = 0i32;
            l25 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store8(vm, 0, l26, 1u32, l25)?;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 1u32)?;
            l28 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l18, host)?;
    l29 = s_i32_0;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_39a5a4c96503_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l1 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l1));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l2 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l0, host)?;
    let __t0 = s_i32_0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_39a5a4c96503(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_39a5a4c96503_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b79fbdbb0255(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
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
    pub fn f_aad5346ca32a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l1, 0i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l3, 0i32, host)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 65i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 90i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 97i32, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 122i32, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l4, 95i32, host)?;
                        }
                    }
                }
            }
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, 48i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l4, 57i32, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l6 = s_i32_0;
            'blk_9: {
                if ops::i64_eq(l3, 0i64) != 0 {
                    'blk_10: {
                        if ops::i32_eqz(l5) != 0 {
                            l7 = 0i32;
                            return Ok(l7);
                        } else {
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i32_eqz(l5) != 0 {
                            s_i32_0 = ops::i32_eqz(l6);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l8 = 0i32;
                            return Ok(l8);
                        } else {
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_c5cf3b94cb66(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                l8 = 127i64;
                l9 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l10 = s_i32_1;
                ops::i64_store(vm, 0, l10, 0u32, l8)?;
                ops::i64_store(vm, 0, l10, 8u32, l9)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l10, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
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
                        l15 = l14;
                        return Ok(l15);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 1u32)?;
                        l17 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, l17, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l16, 2u32)?;
                        l18 = s_i32_0;
                        l19 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l20 = s_i32_0;
                        ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                        ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                        l21 = l20;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l22 = s_i32_0;
                        ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                        ops::i32_store(vm, 0, l22, 4u32, l21)?;
                        l23 = l22;
                        return Ok(l23);
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l24 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l25 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l24)?;
    ops::i32_store(vm, 0, l26, 4u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_e5b26d426dbc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l2 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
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
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, s_i32_1, host)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l7, host)?;
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_13f1e942dbfa(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    l1 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l1)?;
    ops::i32_store(vm, 0, l5, 4u32, l3)?;
    ops::i32_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_0896555f96e7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_lt_u(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            l1 = 0i32;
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
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_d48593e491cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
    'blk_1: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            s_i32_0 = ops::i32_eq(l1, s_i32_1);
        }
    }
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_4b27aea61af1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l7 = s_i32_0;
            l8 = 0i32;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l7, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l7, s_i32_1);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l8 = s_i32_0;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_5: {
                        if ops::i32_eq(l7, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l7, s_i32_1);
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l8 = s_i32_0;
                        } else {
                            l9 = l3;
                            return Ok(l9);
                        }
                    }
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            l10 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                        break 'blk_7;
                    }
                    l11 = 1114112i64;
                    l12 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l13 = s_i32_2;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l13, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l14 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l14, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l14, s_i32_1);
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l15 = ops::i64_add(l3, 1i64);
                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                            'blk_11: {
                                if ops::i32_eq(l14, s_i32_1) != 0 {
                                    'blk_12: {
                                        if ops::i64_lt_u(l15, l2) != 0 {
                                            l16 = 1114112i64;
                                            l17 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l18 = s_i32_2;
                                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l15, l18, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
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
                                if ops::i32_eq(l14, l8) != 0 {
                                    l10 = 1i32;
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
                if ops::i32_eqz(l10) != 0 {
                    l19 = l3;
                    return Ok(l19);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l20 = l3;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_4f7eecfe58d8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, 0i64, host)?;
    l1 = s_i64_0;
    l2 = l0;
    l3 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_le_u(l3, l4) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = ops::i64_le_u(l4, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l2, l3, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            s_i32_0 = l11;
        }
    }
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l13 = s_i32_0;
            s_i32_0 = l13;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_ebe895c80e09(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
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
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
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
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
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
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                l8 = 127i64;
                l9 = 0i64;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                l10 = s_i32_1;
                ops::i64_store(vm, 0, l10, 0u32, l8)?;
                ops::i64_store(vm, 0, l10, 8u32, l9)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l10, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l11 = 0i32;
                        return Ok(l11);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                l12 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l12, 1u32)?;
                        l13 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l1, l13, host)?;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l12, 2u32)?;
                        l14 = s_i32_0;
                        l15 = 0i32;
                        return Ok(l15);
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l1, host)?;
    l16 = s_i32_0;
    l17 = 0i64;
    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
    l18 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l17, l18)) != 0 {
                break 'blk_6;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l16, l17, 0i32, host)?;
            l19 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, 32i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, 9i32, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, 10i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, 13i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_11: {
                if s_i32_0 != 0 {
                    l17 = ops::i64_add(l17, 1i64);
                } else {
                    break 'blk_6;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    'blk_12: {
        'blk_13: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l18, l17)) != 0 {
                break 'blk_12;
            }
            l20 = ops::i64_sub(l18, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l16, l20, 0i32, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l21, 32i32, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l21, 9i32, host)?;
                    'blk_15: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l21, 10i32, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l21, 13i32, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l18 = l20;
                } else {
                    break 'blk_12;
                }
            }
            continue 'blk_13;
            break 'blk_13;
        }
    }
    l22 = l16;
    l23 = l17;
    l24 = l18;
    'blk_18: {
        if ops::i64_le_u(l23, l24) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
            s_i32_0 = ops::i64_le_u(l24, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l25 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l22, l23, l24, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l27 = s_i32_0;
            ops::i32_store8(vm, 0, l27, 0u32, l25)?;
            ops::i32_store(vm, 0, l27, 4u32, l26)?;
            s_i32_0 = l27;
        } else {
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l31 = s_i32_0;
            ops::i32_store8(vm, 0, l31, 0u32, l28)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            s_i32_0 = l31;
        }
    }
    l32 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
            l33 = s_i32_0;
            s_i32_0 = l33;
        } else {
            l34 = 0i32;
            return Ok(l34);
        }
    }
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
    l36 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l37, 16u32, 8319381534359373358i64)?;
    ops::i32_store8(vm, 0, l37, 24u32, 58i32)?;
    l38 = l37;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l39 = s_i32_0;
    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
    ops::i32_store(vm, 0, l39, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l39, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l39, 16u32, 4211838038318411590i64)?;
    l40 = l39;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 23i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l41, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l41, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l41, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l41, 19u32, 109i32)?;
    ops::i32_store8(vm, 0, l41, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l41, 21u32, 116i32)?;
    ops::i32_store8(vm, 0, l41, 22u32, 95i32)?;
    l42 = l41;
    l43 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
    'blk_21: {
        if ops::i64_ge_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l44 = l35;
            l45 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
            l46 = ops::i64_extend_i32_u(s_i32_0);
            'blk_22: {
                if ops::i64_le_u(l45, l46) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l44, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l46, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_23: {
                if s_i32_0 != 0 {
                    l47 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l44, l45, l46, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                    ops::i32_store(vm, 0, l49, 4u32, l48)?;
                    s_i32_0 = l49;
                } else {
                    l50 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
                    ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
                    l52 = l51;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store8(vm, 0, l53, 0u32, l50)?;
                    ops::i32_store(vm, 0, l53, 4u32, l52)?;
                    s_i32_0 = l53;
                }
            }
            l54 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l54, 0u32)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l54, 4u32)?;
                    l55 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l55, l38, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l56 = s_i32_0;
            'blk_25: {
                if l56 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    l43 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    'blk_26: {
        if ops::i64_eq(l43, 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l40, 4u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i64_ge_u(l36, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_27: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l57 = l35;
            l58 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l59 = ops::i64_extend_i32_u(s_i32_0);
            'blk_28: {
                if ops::i64_le_u(l58, l59) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l59, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    l60 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l57, l58, l59, host)?;
                    l61 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store8(vm, 0, l62, 0u32, l60)?;
                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                    s_i32_0 = l62;
                } else {
                    l63 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store8(vm, 0, l66, 0u32, l63)?;
                    ops::i32_store(vm, 0, l66, 4u32, l65)?;
                    s_i32_0 = l66;
                }
            }
            l67 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l67, 0u32)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l67, 4u32)?;
                    l68 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l68, l40, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l69 = s_i32_0;
            'blk_31: {
                if l69 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                    l43 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_32: {
        if ops::i64_eq(l43, 0i64) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = ops::i64_ge_u(l36, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_33: {
        if s_i32_0 != 0 {
            l70 = l35;
            l71 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l72 = ops::i64_extend_i32_u(s_i32_0);
            'blk_34: {
                if ops::i64_le_u(l71, l72) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l70, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l72, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    l73 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l70, l71, l72, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                    ops::i32_store(vm, 0, l75, 4u32, l74)?;
                    s_i32_0 = l75;
                } else {
                    l76 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l76)?;
                    ops::i32_store(vm, 0, l79, 4u32, l78)?;
                    s_i32_0 = l79;
                }
            }
            l80 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l81, l42, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l82 = s_i32_0;
            'blk_37: {
                if l82 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    l43 = ops::i64_extend_i32_u(s_i32_0);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 30i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
    ops::i32_store(vm, 0, l83, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l83, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l83, 16u32, 8245922088697819764i64)?;
    ops::i32_store8(vm, 0, l83, 24u32, 109i32)?;
    ops::i32_store8(vm, 0, l83, 25u32, 97i32)?;
    ops::i32_store8(vm, 0, l83, 26u32, 116i32)?;
    ops::i32_store8(vm, 0, l83, 27u32, 105i32)?;
    ops::i32_store8(vm, 0, l83, 28u32, 111i32)?;
    ops::i32_store8(vm, 0, l83, 29u32, 110i32)?;
    l84 = l83;
    s_i32_1 = ops::i32_load(vm, 0, l84, 4u32)?;
    'blk_38: {
        if ops::i64_ne(ops::i64_sub(l36, l43), ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l85 = 0i32;
            return Ok(l85);
        } else {
        }
    }
    l86 = 0i64;
    'blk_39: {
        'blk_40: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l84, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l86, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_39;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l35, ops::i64_add(l43, l86), 0i32, host)?;
            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l84, l86, 0i32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
            'blk_41: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l87 = 0i32;
                    return Ok(l87);
                } else {
                }
            }
            l86 = ops::i64_add(l86, 1i64);
            continue 'blk_40;
            break 'blk_40;
        }
    }
    l88 = 1i32;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_2e5391ad1289(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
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
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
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
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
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
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l9, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l9, 49u32, 91i32)?;
            ops::i32_store8(vm, 0, l9, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l9, 51u32, 116i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l10 = s_i32_1;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l10, 16u32, 7596482257006520690i64)?;
            ops::i32_store8(vm, 0, l10, 24u32, 116i32)?;
            ops::i32_store8(vm, 0, l10, 25u32, 101i32)?;
            ops::i32_store8(vm, 0, l10, 26u32, 114i32)?;
            ops::i32_store8(vm, 0, l10, 27u32, 97i32)?;
            ops::i32_store8(vm, 0, l10, 28u32, 108i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l11 = s_i32_1;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7954884667833999648i64)?;
            ops::i32_store8(vm, 0, l11, 24u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l8)?;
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
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l1, l17, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            l21 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l24, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l24, 24u32, 2319413397015446560i64)?;
            ops::i64_store(vm, 0, l24, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l24, 40u32, 6730469567299351387i64)?;
            ops::i64_store(vm, 0, l24, 48u32, 7809649008907480096i64)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l24, host)?;
            l25 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, l18)?;
            ops::i32_store(vm, 0, l26, 4u32, l23)?;
            ops::i32_store(vm, 0, l26, 8u32, l25)?;
            l27 = l26;
            return Ok(l27);
        } else {
        }
    }
    l28 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_lt_u(ops::i64_add(l1, 4i64), l2) != 0 {
            l29 = 1114112i64;
            l30 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_2;
            ops::i64_store(vm, 0, l31, 0u32, l29)?;
            ops::i64_store(vm, 0, l31, 8u32, l30)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l28, l31, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l1, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l33 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    l36 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l37 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l39, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l39, 24u32, 2334102040633155684i64)?;
                    ops::i64_store(vm, 0, l39, 32u32, 6730469567299351387i64)?;
                    ops::i64_store(vm, 0, l39, 40u32, 7809649008907480096i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                    l40 = s_i32_1;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 7954884667833999648i64)?;
                    ops::i32_store8(vm, 0, l40, 24u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l39, l40, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l33)?;
                    ops::i32_store(vm, 0, l42, 4u32, l38)?;
                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(l43);
                } else {
                }
            }
            l44 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
            l45 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l32, 16u32)?;
            l46 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l49 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l44)?;
            ops::i32_store(vm, 0, l51, 4u32, l48)?;
            ops::i32_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            return Ok(l52);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 32i64, host)?;
    l53 = s_i32_0;
    l54 = l28;
    l55 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l54, l2)) != 0 {
                break 'blk_7;
            }
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l54, l58, host)?;
            l59 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l59, s_i32_1, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l54 = ops::i64_add(l54, 1i64);
                    l55 = 1i32;
                    break 'blk_7;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l59, s_i32_1, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l60 = ops::i64_add(l54, 1i64);
                    'blk_11: {
                        if ops::i64_ge_u(l60, l2) != 0 {
                            l61 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l62 = s_i32_0;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            l63 = l62;
                            l64 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l65 = s_i32_0;
                            ops::i32_store(vm, 0, l65, 0u32, l63)?;
                            ops::i64_store(vm, 0, l65, 8u32, l64)?;
                            l66 = l65;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                            l67 = s_i32_0;
                            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                            ops::i32_store(vm, 0, l67, 4u32, 24i32)?;
                            ops::i32_store(vm, 0, l67, 8u32, 24i32)?;
                            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l67, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l67, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l67, 32u32, 8462580829199294752i64)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 6566369654500324463i64)?;
                            ops::i32_store8(vm, 0, l68, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l68, 25u32, 116i32)?;
                            ops::i32_store8(vm, 0, l68, 26u32, 114i32)?;
                            ops::i32_store8(vm, 0, l68, 27u32, 105i32)?;
                            ops::i32_store8(vm, 0, l68, 28u32, 110i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l67, l68, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
                            l69 = s_i32_1;
                            ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                            ops::i32_store(vm, 0, l69, 4u32, 10i32)?;
                            ops::i32_store(vm, 0, l69, 8u32, 10i32)?;
                            ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l69, 16u32, 8243122689106009447i64)?;
                            ops::i32_store8(vm, 0, l69, 24u32, 97i32)?;
                            ops::i32_store8(vm, 0, l69, 25u32, 108i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l69, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l71 = s_i32_0;
                            ops::i32_store(vm, 0, l71, 0u32, l61)?;
                            ops::i32_store(vm, 0, l71, 4u32, l66)?;
                            ops::i32_store(vm, 0, l71, 8u32, l70)?;
                            l72 = l71;
                            return Ok(l72);
                        } else {
                        }
                    }
                    l73 = 1114112i64;
                    l74 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l75 = s_i32_2;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l60, l75, host)?;
                    l76 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l76, s_i32_1, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l77 = ops::i64_add(l54, 2i64);
                            'blk_13: {
                                if ops::i64_ge_u(l77, l2) != 0 {
                                    l78 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                    l80 = l79;
                                    l81 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, l80)?;
                                    ops::i64_store(vm, 0, l82, 8u32, l81)?;
                                    l83 = l82;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    vm.deduct_1(host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l84, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l84, 24u32, 2320819672387372064i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l85 = s_i32_1;
                                    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
                                    ops::i32_store(vm, 0, l85, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l85, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l85, 16u32, 6998705354278400869i64)?;
                                    ops::i32_store8(vm, 0, l85, 24u32, 102i32)?;
                                    ops::i32_store8(vm, 0, l85, 25u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l85, 26u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l85, 27u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l85, 28u32, 32i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l84, l85, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                                    l86 = s_i32_1;
                                    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                                    ops::i32_store(vm, 0, l86, 4u32, 16i32)?;
                                    ops::i32_store(vm, 0, l86, 8u32, 16i32)?;
                                    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l86, 16u32, 2321943373568566084i64)?;
                                    ops::i64_store(vm, 0, l86, 24u32, 7598263560126361193i64)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
                                    l87 = s_i32_2;
                                    ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
                                    ops::i32_store(vm, 0, l87, 4u32, 11i32)?;
                                    ops::i32_store(vm, 0, l87, 8u32, 11i32)?;
                                    ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l87, 16u32, 7310584008249534318i64)?;
                                    ops::i32_store8(vm, 0, l87, 24u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l87, 25u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l87, 26u32, 108i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l86, l87, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l88 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l89 = s_i32_0;
                                    ops::i32_store(vm, 0, l89, 0u32, l78)?;
                                    ops::i32_store(vm, 0, l89, 4u32, l83)?;
                                    ops::i32_store(vm, 0, l89, 8u32, l88)?;
                                    l90 = l89;
                                    return Ok(l90);
                                } else {
                                }
                            }
                            l91 = 1114112i64;
                            l92 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l93 = s_i32_3;
                            ops::i64_store(vm, 0, l93, 0u32, l91)?;
                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l77, l93, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l53, s_i32_1, host)?;
                            l54 = ops::i64_add(l77, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l53, l76, host)?;
                            l54 = ops::i64_add(l60, 1i64);
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l59, s_i32_1, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l94 = ops::i64_add(l54, 1i64);
                            'blk_15: {
                                if ops::i64_ge_u(l94, l2) != 0 {
                                    l95 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                                    l97 = l96;
                                    l98 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store(vm, 0, l99, 0u32, l97)?;
                                    ops::i64_store(vm, 0, l99, 8u32, l98)?;
                                    l100 = l99;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 40i32, host)?;
                                    l101 = s_i32_0;
                                    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
                                    ops::i32_store(vm, 0, l101, 4u32, 24i32)?;
                                    ops::i32_store(vm, 0, l101, 8u32, 24i32)?;
                                    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l101, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l101, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l101, 32u32, 7575166106581824357i64)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l102 = s_i32_1;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l102, 16u32, 7956016061203816558i64)?;
                                    ops::i32_store8(vm, 0, l102, 24u32, 103i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l101, l102, host)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
                                    l103 = s_i32_1;
                                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                                    ops::i32_store(vm, 0, l103, 4u32, 9i32)?;
                                    ops::i32_store(vm, 0, l103, 8u32, 9i32)?;
                                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l103, 16u32, 7021786319683330141i64)?;
                                    ops::i32_store8(vm, 0, l103, 24u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, l103, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l104 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, l95)?;
                                    ops::i32_store(vm, 0, l105, 4u32, l100)?;
                                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                                    l106 = l105;
                                    return Ok(l106);
                                } else {
                                }
                            }
                            l107 = 1114112i64;
                            l108 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l109 = s_i32_3;
                            ops::i64_store(vm, 0, l109, 0u32, l107)?;
                            ops::i64_store(vm, 0, l109, 8u32, l108)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l94, l109, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l53, s_i32_1, host)?;
                            l54 = ops::i64_add(l94, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l53, l59, host)?;
                            l54 = ops::i64_add(l54, 1i64);
                        }
                    }
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_16: {
        if ops::i32_eqz(l55) != 0 {
            l110 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            l113 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i32_store(vm, 0, l114, 0u32, l112)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 50i32, host)?;
            l116 = s_i32_0;
            ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
            ops::i32_store(vm, 0, l116, 4u32, 34i32)?;
            ops::i32_store(vm, 0, l116, 8u32, 34i32)?;
            ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l116, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l116, 24u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l116, 32u32, 7021786319683330141i64)?;
            ops::i64_store(vm, 0, l116, 40u32, 7308626857453232236i64)?;
            ops::i32_store8(vm, 0, l116, 48u32, 110i32)?;
            ops::i32_store8(vm, 0, l116, 49u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l116, host)?;
            l117 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, l110)?;
            ops::i32_store(vm, 0, l118, 4u32, l115)?;
            ops::i32_store(vm, 0, l118, 8u32, l117)?;
            l119 = l118;
            return Ok(l119);
        } else {
        }
    }
    l120 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l53, host)?;
    l121 = s_i32_0;
    l122 = l54;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l123 = s_i32_0;
    ops::i32_store(vm, 0, l123, 0u32, l121)?;
    ops::i64_store(vm, 0, l123, 8u32, l122)?;
    l124 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
    ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
    l126 = l125;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l127 = s_i32_0;
    ops::i32_store(vm, 0, l127, 0u32, l120)?;
    ops::i32_store(vm, 0, l127, 4u32, l124)?;
    ops::i32_store(vm, 0, l127, 8u32, l126)?;
    l128 = l127;
    return Ok(l128);
    }

    #[inline(never)]
    pub fn f_955d96cdd7c8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l1)) != 0 {
                break 'blk_3;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l7, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l11 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_5: {
                if ops::i32_eq(l11, s_i32_1) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_6: {
                        if ops::i64_gt_u(l7, l1) != 0 {
                            l12 = 0i32;
                            return Ok(l12);
                        } else {
                        }
                    }
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
                    'blk_7: {
                        if ops::i32_eq(l11, s_i32_1) != 0 {
                            l13 = ops::i64_eq(ops::i64_add(l7, 1i64), l1);
                            return Ok(l13);
                        } else {
                            l7 = ops::i64_add(l7, 1i64);
                        }
                    }
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l14 = 0i32;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_98d4f7574afc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l1 = 0i32;
            return Ok(l1);
        } else {
        }
    }
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                'blk_5: {
                    if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                        s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                        s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l7 = 0i32;
                        return Ok(l7);
                    } else {
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l8 = 0i32;
                        return Ok(l8);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l9 = 1i32;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_e229e76db7ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l1, 5i64) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l6 = 0i32;
            return Ok(l6);
        } else {
        }
    }
    l7 = 1114112i64;
    l8 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_2;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 1i64, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l10 = 0i32;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 2i64, l13, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_4: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l14 = 0i32;
            return Ok(l14);
        } else {
        }
    }
    l15 = 3i64;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, l1)) != 0 {
                break 'blk_5;
            }
            l16 = 1114112i64;
            l17 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l18 = s_i32_2;
            ops::i64_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l15, l18, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l19 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l19, s_i32_1) != 0 {
                    l15 = ops::i64_add(l15, 2i64);
                    'blk_8: {
                        if ops::i64_gt_u(l15, l1) != 0 {
                            l20 = 0i32;
                            return Ok(l20);
                        } else {
                        }
                    }
                    continue 'blk_6;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
            'blk_9: {
                if ops::i32_eq(l19, s_i32_1) != 0 {
                    l21 = ops::i64_eq(ops::i64_add(l15, 1i64), l1);
                    return Ok(l21);
                } else {
                }
            }
            l15 = ops::i64_add(l15, 1i64);
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l22 = 0i32;
    return Ok(l22);
    }

    #[inline(never)]
    pub fn f_4b2254dd2e2d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l2 = s_i32_0;
            let __t0 = l2;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l1, 8u32)?;
            l3 = s_i32_0;
            s_i32_0 = 0i32;
        }
    }
    l4 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
    }

    #[inline(never)]
    pub fn f_4b2254dd2e2d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4b2254dd2e2d_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8c824ccff6db_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l2 = 0i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l2));
        } else {
        }
    }
    let __t0 = l1;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
    }

    #[inline(never)]
    pub fn f_8c824ccff6db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8c824ccff6db_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f45c77f4909a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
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
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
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
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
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
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = 1i32;
            l19 = 0i64;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l18)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(l29);
        } else {
        }
    }
    l30 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l30, l2) != 0 {
            l31 = 2i32;
            l32 = 0i64;
            l33 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i64_store(vm, 0, l34, 0u32, l32)?;
            ops::i64_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 56i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l39, 16u32, 2334956331002456397i64)?;
            ops::i64_store(vm, 0, l39, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l39, 32u32, 7237124211727363948i64)?;
            ops::i64_store(vm, 0, l39, 40u32, 7309464379597594725i64)?;
            ops::i64_store(vm, 0, l39, 48u32, 8387498147775930738i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
            l40 = s_i32_1;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 3762230149431456357i64)?;
            ops::i32_store8(vm, 0, l40, 24u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l39, l40, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l31)?;
            ops::i32_store(vm, 0, l42, 4u32, l38)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            return Ok(l43);
        } else {
        }
    }
    l44 = 1114112i64;
    l45 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l46 = s_i32_2;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l30, l46, host)?;
    l47 = s_i32_0;
    l49 = 0i64;
    l50 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l51 = s_i32_0;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    l48 = l51;
    l52 = ops::i64_add(l30, 1i64);
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l47, s_i32_1, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l47, s_i32_1, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l53 = ops::i64_add(l30, 1i64);
            'blk_6: {
                if ops::i64_ge_u(l53, l2) != 0 {
                    l54 = 2i32;
                    l55 = 0i64;
                    l56 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    l59 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l62 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l62, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l62, 24u32, 2334395545444115744i64)?;
                    ops::i64_store(vm, 0, l62, 32u32, 2336646327311561327i64)?;
                    ops::i32_store8(vm, 0, l62, 40u32, 113i32)?;
                    ops::i32_store8(vm, 0, l62, 41u32, 117i32)?;
                    ops::i32_store8(vm, 0, l62, 42u32, 111i32)?;
                    ops::i32_store8(vm, 0, l62, 43u32, 116i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l63 = s_i32_1;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l63, 16u32, 2333783937990074469i64)?;
                    ops::i32_store8(vm, 0, l63, 24u32, 54i32)?;
                    ops::i32_store8(vm, 0, l63, 25u32, 52i32)?;
                    ops::i32_store8(vm, 0, l63, 26u32, 49i32)?;
                    ops::i32_store8(vm, 0, l63, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l63, 28u32, 112i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l62, l63, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
                    l64 = s_i32_1;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 14i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 14i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 8242558622331006569i64)?;
                    ops::i32_store8(vm, 0, l64, 24u32, 105i32)?;
                    ops::i32_store8(vm, 0, l64, 25u32, 112i32)?;
                    ops::i32_store8(vm, 0, l64, 26u32, 116i32)?;
                    ops::i32_store8(vm, 0, l64, 27u32, 105i32)?;
                    ops::i32_store8(vm, 0, l64, 28u32, 111i32)?;
                    ops::i32_store8(vm, 0, l64, 29u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l64, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l65 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l66 = s_i32_0;
                    ops::i32_store(vm, 0, l66, 0u32, l54)?;
                    ops::i32_store(vm, 0, l66, 4u32, l61)?;
                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                    l67 = l66;
                    return Ok(l67);
                } else {
                }
            }
            l68 = 1114112i64;
            l69 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l70 = s_i32_2;
            ops::i64_store(vm, 0, l70, 0u32, l68)?;
            ops::i64_store(vm, 0, l70, 8u32, l69)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l53, l70, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l48 = s_i32_0;
            l52 = ops::i64_add(l53, 1i64);
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l47, s_i32_1, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l47, s_i32_1, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l71 = 2i32;
                    l72 = 0i64;
                    l73 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i64_store(vm, 0, l74, 0u32, l72)?;
                    ops::i64_store(vm, 0, l74, 8u32, l73)?;
                    l75 = l74;
                    l76 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l75)?;
                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
                    l79 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l79, 24u32, 7309449274987998837i64)?;
                    ops::i64_store(vm, 0, l79, 32u32, 8386033933479714916i64)?;
                    ops::i32_store8(vm, 0, l79, 40u32, 111i32)?;
                    ops::i32_store8(vm, 0, l79, 41u32, 109i32)?;
                    ops::i32_store8(vm, 0, l79, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l79, 43u32, 99i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                    l80 = s_i32_1;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l80, 16u32, 7575175955110392864i64)?;
                    ops::i32_store8(vm, 0, l80, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l80, 25u32, 32i32)?;
                    ops::i32_store8(vm, 0, l80, 26u32, 68i32)?;
                    ops::i32_store8(vm, 0, l80, 27u32, 99i32)?;
                    ops::i32_store8(vm, 0, l80, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l79, l80, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
                    l81 = s_i32_1;
                    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                    ops::i32_store(vm, 0, l81, 4u32, 19i32)?;
                    ops::i32_store(vm, 0, l81, 8u32, 19i32)?;
                    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l81, 16u32, 6876549611338675254i64)?;
                    ops::i64_store(vm, 0, l81, 24u32, 8390322045806929252i64)?;
                    ops::i32_store8(vm, 0, l81, 32u32, 105i32)?;
                    ops::i32_store8(vm, 0, l81, 33u32, 111i32)?;
                    ops::i32_store8(vm, 0, l81, 34u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l81, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                    l82 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, l71)?;
                    ops::i32_store(vm, 0, l83, 4u32, l78)?;
                    ops::i32_store(vm, 0, l83, 8u32, l82)?;
                    l84 = l83;
                    return Ok(l84);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l47, host)?;
            l48 = s_i32_0;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l48, host)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l85 = 2i32;
            l86 = 0i64;
            l87 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l88 = s_i32_0;
            ops::i64_store(vm, 0, l88, 0u32, l86)?;
            ops::i64_store(vm, 0, l88, 8u32, l87)?;
            l89 = l88;
            l90 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, l89)?;
            ops::i64_store(vm, 0, l91, 8u32, l90)?;
            l92 = l91;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l93 = s_i32_0;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l93, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l93, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l93, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l93, 40u32, 8389754633415958644i64)?;
            ops::i32_store8(vm, 0, l93, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l93, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l93, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l93, 51u32, 100i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l94, 16u32, 2336920843957379173i64)?;
            ops::i32_store8(vm, 0, l94, 24u32, 68i32)?;
            ops::i32_store8(vm, 0, l94, 25u32, 99i32)?;
            ops::i32_store8(vm, 0, l94, 26u32, 32i32)?;
            ops::i32_store8(vm, 0, l94, 27u32, 54i32)?;
            ops::i32_store8(vm, 0, l94, 28u32, 52i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l93, l94, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l95 = s_i32_1;
            ops::i32_store(vm, 0, l95, 0u32, ops::i32_add(l95, 16i32))?;
            ops::i32_store(vm, 0, l95, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l95, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l95, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l95, 16u32, 7306069423321784369i64)?;
            ops::i64_store(vm, 0, l95, 24u32, 8028075836918883187i64)?;
            ops::i32_store8(vm, 0, l95, 32u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l95, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l96 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, l85)?;
            ops::i32_store(vm, 0, l97, 4u32, l92)?;
            ops::i32_store(vm, 0, l97, 8u32, l96)?;
            l98 = l97;
            return Ok(l98);
        } else {
        }
    }
    l99 = 0i32;
    l100 = l48;
    l101 = l52;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l102 = s_i32_0;
    ops::i32_store(vm, 0, l102, 0u32, l100)?;
    ops::i64_store(vm, 0, l102, 8u32, l101)?;
    l103 = l102;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l104 = s_i32_0;
    ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
    ops::i32_store(vm, 0, l104, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l104, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
    l105 = l104;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l106 = s_i32_0;
    ops::i32_store(vm, 0, l106, 0u32, l99)?;
    ops::i32_store(vm, 0, l106, 4u32, l103)?;
    ops::i32_store(vm, 0, l106, 8u32, l105)?;
    l107 = l106;
    return Ok(l107);
    }

    #[inline(never)]
    pub fn f_ec47cfe5c291_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    l2 = 1114112i64;
    l3 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l4 = s_i32_2;
    ops::i64_store(vm, 0, l4, 0u32, l2)?;
    ops::i64_store(vm, 0, l4, 8u32, l3)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
            l5 = 1i32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    let __t0 = l0;
    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
    }

    #[inline(never)]
    pub fn f_ec47cfe5c291(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ec47cfe5c291_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d1715351e030(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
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
    l3 = 1114112i64;
    l4 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_2;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, 0i64, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_3: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    'blk_4: {
                        if ops::i32_eq(l6, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l6, s_i32_1);
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_6: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_7: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            return Ok(l8);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
    'blk_9: {
        if ops::i32_eq(l6, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            'blk_10: {
                if ops::i32_eq(l6, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l6, s_i32_1);
                }
            }
        }
    }
    l9 = s_i32_0;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_35e5a0863ba9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
                        s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                        'blk_5: {
                            if ops::i32_ge_u(l6, s_i32_1) != 0 {
                                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                s_i32_0 = ops::i32_le_u(l6, s_i32_1);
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
    pub fn f_cbafb532cca0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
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
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l6 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_ne(l6, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_2: {
                if ops::i32_eq(l5, s_i32_1) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eq(l5, s_i32_1);
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l6;
            return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 2usize, __t0, __t1, __t2);
        } else {
        }
    }
    l7 = ops::i64_add(l1, 1i64);
    l8 = 1i64;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_4: {
        if ops::i32_ne(l5, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = ops::i32_ne(l6, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i64_lt_u(l7, l4) != 0 {
                            s_i32_0 = ops::i64_gt_u(l8, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l7, l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l12 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_9: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            l7 = ops::i64_add(l7, 2i64);
                            'blk_10: {
                                if ops::i64_gt_u(l7, l4) != 0 {
                                    l7 = l4;
                                } else {
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_11: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            l13 = ops::i64_add(l7, 1i64);
                            'blk_12: {
                                if ops::i64_lt_u(l13, l4) != 0 {
                                    l14 = 1114112i64;
                                    l15 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l16 = s_i32_2;
                                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l13, l16, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    s_i64_0 = 2i64;
                                }
                            }
                            l17 = s_i64_0;
                            l7 = ops::i64_add(l7, l17);
                            'blk_14: {
                                if ops::i64_gt_u(l7, l4) != 0 {
                                    l7 = l4;
                                } else {
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_15: {
                        if ops::i32_eq(l12, l5) != 0 {
                            l8 = ops::i64_add(l8, 1i64);
                            l7 = ops::i64_add(l7, 1i64);
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_16: {
                        if ops::i32_eq(l12, l6) != 0 {
                            l8 = ops::i64_sub(l8, 1i64);
                            l7 = ops::i64_add(l7, 1i64);
                            continue 'blk_7;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_17: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            l7 = ops::i64_add(l7, 1i64);
                            'blk_18: {
                                'blk_19: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l7, l4)) != 0 {
                                        break 'blk_18;
                                    }
                                    l18 = 1114112i64;
                                    l19 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l7, l20, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l21 = s_i32_0;
                                    l7 = ops::i64_add(l7, 1i64);
                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    'blk_20: {
                                        if ops::i32_eq(l21, s_i32_1) != 0 {
                                            break 'blk_18;
                                        } else {
                                        }
                                    }
                                    continue 'blk_19;
                                    break 'blk_19;
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_21: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(l12, s_i32_1);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            'blk_23: {
                                if ops::i32_eq(l12, s_i32_1) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                                    s_i32_0 = ops::i32_eq(l12, s_i32_1);
                                }
                            }
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l7, host)?;
                            l7 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_25: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                            l7 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                    'blk_26: {
                        if ops::i32_eq(l12, s_i32_1) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                            l7 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l22 = l7;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l22));
        } else {
        }
    }
    'blk_27: {
        'blk_28: loop {
            vm.deduct_1(host)?;
            'blk_29: {
                if ops::i64_lt_u(l7, l4) != 0 {
                    s_i32_0 = ops::i64_gt_u(l8, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_27;
            }
            l23 = 1114112i64;
            l24 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l25 = s_i32_2;
            ops::i64_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l7, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l26, host)?;
            l27 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_30: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    l7 = ops::i64_add(l7, 2i64);
                    'blk_31: {
                        if ops::i64_gt_u(l7, l4) != 0 {
                            l7 = l4;
                        } else {
                        }
                    }
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_32: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    l28 = ops::i64_add(l7, 1i64);
                    'blk_33: {
                        if ops::i64_lt_u(l28, l4) != 0 {
                            l29 = 1114112i64;
                            l30 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l31 = s_i32_2;
                            ops::i64_store(vm, 0, l31, 0u32, l29)?;
                            ops::i64_store(vm, 0, l31, 8u32, l30)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l28, l31, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_34: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 3i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l32 = s_i64_0;
                    l7 = ops::i64_add(l7, l32);
                    'blk_35: {
                        if ops::i64_gt_u(l7, l4) != 0 {
                            l7 = l4;
                        } else {
                        }
                    }
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l2, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_add(l8, 1i64);
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l26, l3, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l8 = ops::i64_sub(l8, 1i64);
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_38: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 11usize)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                    l7 = s_i64_0;
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_1, host)?;
            'blk_39: {
                if ops::i32_eq(l27, s_i32_1) != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 12usize)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_2, host)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l7, s_i32_2, host)?;
                    l7 = s_i64_0;
                    continue 'blk_28;
                } else {
                }
            }
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_28;
            break 'blk_28;
        }
    }
    l33 = l7;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l33));
    }

    #[inline(never)]
    pub fn f_cbafb532cca0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_cbafb532cca0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

}
